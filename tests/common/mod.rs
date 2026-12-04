//! A local HTTP/1.1 server for the live read tests: each connection it accepts gets the next of its
//! replies, and it records every request and whether the client closed the connection.

#![allow(dead_code)]

use std::sync::{Arc, Mutex};
use std::time::Duration;

use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::{TcpListener, TcpStream};
use tokio::sync::Notify;

#[derive(Clone, Debug)]
pub enum Reply {
    /// A whole JSON answer with this status.
    Status(u16, String),
    /// An event stream of these chunks, then a close of the connection or, held, nothing more until
    /// the client closes it.
    Events { chunks: Vec<String>, held: bool },
    /// No response: the connection closes once the request is read.
    Hangup,
    /// No response, and the connection held open until the client closes it.
    Silent,
}

impl Reply {
    pub fn status(status: u16, body: &str) -> Self {
        Self::Status(status, body.to_string())
    }

    pub fn events(chunks: &[&str]) -> Self {
        Self::Events {
            chunks: chunks.iter().map(|chunk| chunk.to_string()).collect(),
            held: false,
        }
    }

    pub fn held(chunks: &[&str]) -> Self {
        Self::Events {
            chunks: chunks.iter().map(|chunk| chunk.to_string()).collect(),
            held: true,
        }
    }
}

pub fn snapshot(answer: &str) -> String {
    let data = answer.replacen('{', "{\"event\":\"stream.snapshot\",", 1);
    format!("event: stream.snapshot\ndata: {data}\n\n")
}

/// `event` with an SSE `id`, as a server that honors the patch preference numbers its snapshots and
/// patches.
pub fn numbered(id: u64, event: &str) -> String {
    format!("id: {id}\n{event}")
}

pub fn patch(id: u64, operations: &str) -> String {
    format!("id: {id}\nevent: stream.patch\ndata: {operations}\n\n")
}

pub fn closed(reason: &str, status: Option<u16>) -> String {
    let status = status.map_or("null".to_string(), |status| status.to_string());
    format!("event: stream.closed\ndata: {{\"reason\":\"{reason}\",\"status\":{status}}}\n\n")
}

#[derive(Clone, Debug)]
pub struct Recorded {
    pub method: String,
    pub target: String,
    pub headers: Vec<(String, String)>,
    pub body: Vec<u8>,
}

impl Recorded {
    pub fn header(&self, name: &str) -> Option<&str> {
        self.headers
            .iter()
            .find(|(each, _)| each == name)
            .map(|(_, value)| value.as_str())
    }

    pub fn header_values(&self, name: &str) -> Vec<&str> {
        self.headers
            .iter()
            .filter(|(each, _)| each == name)
            .map(|(_, value)| value.as_str())
            .collect()
    }

    pub fn headers_except(&self, names: &[&str]) -> Vec<(String, String)> {
        let mut headers: Vec<_> = self
            .headers
            .iter()
            .filter(|(each, _)| !names.contains(&each.as_str()))
            .cloned()
            .collect();
        headers.sort();
        headers
    }
}

#[derive(Default)]
struct Log {
    requests: Vec<Recorded>,
    closed: Vec<bool>,
}

pub struct Server {
    url: String,
    log: Arc<Mutex<Log>>,
    changed: Arc<Notify>,
}

impl Server {
    /// Serves `replies` to the connections it accepts, in order; a connection past the last gets a
    /// 500.
    pub async fn start(replies: Vec<Reply>) -> Self {
        let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let url = format!("http://{}/api/v1", listener.local_addr().unwrap());
        let log = Arc::new(Mutex::new(Log::default()));
        let changed = Arc::new(Notify::new());
        let (accepting, notify) = (log.clone(), changed.clone());
        tokio::spawn(async move {
            let mut replies = replies.into_iter();
            while let Ok((socket, _)) = listener.accept().await {
                let reply = replies.next().unwrap_or_else(|| {
                    Reply::status(500, r#"{"error":{"message":"no reply left"}}"#)
                });
                tokio::spawn(serve(socket, reply, accepting.clone(), notify.clone()));
            }
        });
        Self { url, log, changed }
    }

    pub fn url(&self) -> String {
        self.url.clone()
    }

    pub fn requests(&self) -> Vec<Recorded> {
        self.log.lock().unwrap().requests.clone()
    }

    /// Whether the client closed connection `index` (0 first) within `within`.
    pub async fn closed(&self, index: usize, within: Duration) -> bool {
        tokio::time::timeout(within, async {
            loop {
                let notified = self.changed.notified();
                if self
                    .log
                    .lock()
                    .unwrap()
                    .closed
                    .get(index)
                    .copied()
                    .unwrap_or(false)
                {
                    return;
                }
                notified.await;
            }
        })
        .await
        .is_ok()
    }
}

async fn serve(mut socket: TcpStream, reply: Reply, log: Arc<Mutex<Log>>, changed: Arc<Notify>) {
    let mut head = Vec::new();
    let mut byte = [0u8; 1];
    while !head.ends_with(b"\r\n\r\n") {
        match socket.read(&mut byte).await {
            Ok(1) => head.push(byte[0]),
            _ => return,
        }
    }
    let head = String::from_utf8_lossy(&head).into_owned();
    let mut lines = head.split("\r\n");
    let mut request_line = lines.next().unwrap_or_default().split(' ');
    let mut recorded = Recorded {
        method: request_line.next().unwrap_or_default().to_string(),
        target: request_line.next().unwrap_or_default().to_string(),
        headers: lines
            .filter_map(|line| line.split_once(": "))
            .map(|(name, value)| (name.to_ascii_lowercase(), value.to_string()))
            .collect(),
        body: Vec::new(),
    };
    let length = recorded
        .header("content-length")
        .and_then(|length| length.parse().ok())
        .unwrap_or(0);
    recorded.body = vec![0; length];
    if socket.read_exact(&mut recorded.body).await.is_err() {
        return;
    }
    let index = {
        let mut log = log.lock().unwrap();
        log.requests.push(recorded);
        log.closed.push(false);
        log.closed.len() - 1
    };
    changed.notify_waiters();

    match reply {
        Reply::Hangup => {}
        Reply::Silent => {
            let mut rest = [0u8; 1];
            while matches!(socket.read(&mut rest).await, Ok(n) if n > 0) {}
        }
        Reply::Status(status, body) => {
            let response = format!(
                "HTTP/1.1 {status} Reply\r\ncontent-type: application/json\r\ncontent-length: {}\r\nconnection: close\r\n\r\n{body}",
                body.len()
            );
            let _ = socket.write_all(response.as_bytes()).await;
        }
        Reply::Events { chunks, held } => {
            let head = "HTTP/1.1 200 OK\r\ncontent-type: text/event-stream\r\ncache-control: no-cache\r\nconnection: close\r\n\r\n";
            if socket.write_all(head.as_bytes()).await.is_err() {
                return;
            }
            for chunk in chunks {
                if socket.write_all(chunk.as_bytes()).await.is_err() {
                    break;
                }
                let _ = socket.flush().await;
            }
            if held {
                let mut rest = [0u8; 64];
                while matches!(socket.read(&mut rest).await, Ok(read) if read > 0) {}
                log.lock().unwrap().closed[index] = true;
                changed.notify_waiters();
                return;
            }
        }
    }
    let _ = socket.shutdown().await;
}
