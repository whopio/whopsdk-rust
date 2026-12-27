//! Live reads: a read's answer now, then again each time it changes.
//!
//! A live read is a GET the API also answers as an event stream: the same request with
//! `Accept: text/event-stream` gets the read's whole answer now and again each time it changes. Its
//! client carries `watch` and `wait_for` beside the read (`watch_<read>` and `wait_for_<read>` for a
//! read not named `retrieve`). They take exactly the read's parameters, then their own options:
//!
//! ```no_run
//! # async fn run() -> Result<(), Box<dyn std::error::Error>> {
//! use std::time::Duration;
//!
//! use futures::StreamExt;
//! use whop_sdk::live::{WaitForOptions, WatchOptions};
//! use whop_sdk::prelude::*;
//!
//! let whop = Whop::new(ClientConfig { token: Some("...".into()), ..Default::default() })?;
//! let request = StatsTimeSeriesRetrieveQueryRequest {
//!     from: "2026-11-01".into(),
//!     to: "2026-11-30".into(),
//!     ..Default::default()
//! };
//!
//! let live = WatchOptions::default();
//! let mut answers = whop.stats.time_series.watch("gmv_usd", &request, None, live);
//! while let Some(series) = answers.next().await {
//!     println!("{:?}", series?.data.points);
//! }
//!
//! let series = whop
//!     .stats
//!     .time_series
//!     .wait_for(
//!         "gmv_usd",
//!         &request,
//!         None,
//!         |series| series.data.points.len() == 30,
//!         WaitForOptions::default().timeout(Duration::from_secs(120)),
//!     )
//!     .await?;
//! # Ok(())
//! # }
//! ```
//!
//! `watch` returns a [`LiveStream`]: a [`futures::Stream`] of the read's answers that does nothing
//! until it is polled. Dropping it closes its connection. [`LiveStream::stop`], or
//! [`StopHandle::stop`] from any thread or task, ends it: a loop waiting on it ends and its
//! connection closes at once, and a stream nobody is polling closes its connection when it is next
//! polled or dropped. `wait_for` closes its connection as it returns.
//!
//! Each connection sends the request the read itself builds. `watch` runs the generated read
//! against a [`RequestExecutor`] that keeps the request instead of sending it: the URL the client's
//! environment routes it to, the query, the body, the client's and the request options' headers.
//! The generated client then sends exactly that, asking for the event stream, so its own auth,
//! user agent and transport apply. Every answer is the generated read's: a snapshot, a patched
//! answer, or an answer that is not an event stream, is handed back to the read through a second
//! executor, so it is parsed as the read parses its response, and an error status is the error the
//! read returns for it. The request options' `max_retries` does not apply, since `watch` reconnects
//! itself.
//!
//! Each connection also asks for changes as JSON Patch, `Prefer:
//! stream-patch="application/json-patch+json"`, added to any `Prefer` the read sends. A server that
//! honors it sends the answer as a `stream.snapshot`, then each change as a `stream.patch`: an
//! RFC 6902 operations array that applies to the answer the event before it built, its SSE `id` one
//! past that event's. `watch` applies each one to the answer it holds and yields the whole patched
//! answer, as it yields a snapshot; a snapshot may still come at any time and replaces the answer. A
//! server that does not honor the preference sends snapshots alone.
//!
//! The client's `timeout` bounds connecting, not the stream. With your own `reqwest_client`, that
//! client sends every connection: a total timeout on it ends each one, and `watch` reconnects.
//!
//! The stream ends, or yields its last item, as the server says:
//!
//! - `not_live` with no status or a 2xx status ends it: the last answer stands and will not change.
//! - `not_live` with any other status, or `unreadable`, yields [`LiveError::Closed`] and ends it.
//! - any other close reconnects.
//! - a stream that ends without a close, or no bytes for 45 seconds, is a drop: `on_disconnect`
//!   gets the error, then it reconnects.
//! - a `stream.patch` whose id does not follow the event before it, whose data is not JSON, or that
//!   does not apply is a drop, [`LiveError::OutOfSync`]: the reconnect starts from a fresh snapshot.
//! - a client error is the error the read returns for it, then the end, as the server ends a read on
//!   one; 408, 429, a server error or a network error is a drop.
//! - a server certificate that fails verification is the read's network error, then the end: every
//!   reconnect would fail it again.
//! - a success that is not an event stream is the read's one answer: it is yielded, then it ends.
//!
//! Reconnects back off: the first waits a random 0 to 1 second (at most `max_backoff`), each after
//! it 1 second doubling up to `max_backoff`, plus up to 25% jitter. The count starts over only after
//! a connection that stayed open at least 30 seconds, not after an answer, since every connection
//! opens with one.

use std::collections::hash_map::RandomState;
use std::collections::HashMap;
use std::fmt;
use std::future::Future;
use std::hash::{BuildHasher, Hasher};
use std::mem::discriminant;
use std::pin::Pin;
use std::sync::{Arc, Mutex};
use std::task::{Context, Poll};
use std::time::Duration;

use futures::future::BoxFuture;
use futures::{Stream, StreamExt};
use reqwest::header::{ACCEPT, CONTENT_TYPE};
use reqwest::{Request, Response};
use serde_json::Value;
use tokio::sync::watch as signal;
use tokio::time::Instant;

use crate::{ApiError, ByteStream, ClientConfig, HttpClient, RequestExecutor, RequestOptions};

mod patch;
mod reads;

pub use patch::PatchError;

const SNAPSHOT_EVENT: &str = "stream.snapshot";
const PATCH_EVENT: &str = "stream.patch";
const CLOSED_EVENT: &str = "stream.closed";
const EVENT_STREAM: &str = "text/event-stream";
const PREFER: &str = "prefer";
// The preference each connection sends: changes as JSON Patch where the server supports them.
const PATCH_PREFERENCE: &str = r#"stream-patch="application/json-patch+json""#;
// The largest id a `stream.patch` may carry: the largest integer a JSON number holds exactly.
const MAX_EVENT_ID: u64 = (1 << 53) - 1;
pub const DEFAULT_MAX_BACKOFF: Duration = Duration::from_secs(30);
pub const DEFAULT_WAIT_FOR_TIMEOUT: Duration = Duration::from_secs(30);

const STEADY_CONNECTION: Duration = Duration::from_secs(30);
const IDLE_TIMEOUT: Duration = Duration::from_secs(45);

/// Observes a drop before `watch` reconnects.
pub type OnDisconnect = Arc<dyn Fn(&LiveError) + Send + Sync>;

/// A predicate `wait_for` fails on.
pub type FailWhen<T> = Box<dyn FnMut(&T) -> bool + Send>;

/// What `watch` takes after the read's parameters: start from `WatchOptions::default()`.
#[derive(Clone)]
#[non_exhaustive]
pub struct WatchOptions {
    /// The longest wait between reconnects.
    pub max_backoff: Duration,
    pub on_disconnect: Option<OnDisconnect>,
}

impl Default for WatchOptions {
    fn default() -> Self {
        Self {
            max_backoff: DEFAULT_MAX_BACKOFF,
            on_disconnect: None,
        }
    }
}

impl WatchOptions {
    pub fn max_backoff(mut self, max_backoff: Duration) -> Self {
        self.max_backoff = max_backoff;
        self
    }

    pub fn on_disconnect(
        mut self,
        on_disconnect: impl Fn(&LiveError) + Send + Sync + 'static,
    ) -> Self {
        self.on_disconnect = Some(Arc::new(on_disconnect));
        self
    }
}

impl fmt::Debug for WatchOptions {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("WatchOptions")
            .field("max_backoff", &self.max_backoff)
            .field("on_disconnect", &self.on_disconnect.is_some())
            .finish()
    }
}

/// What `wait_for` takes after the read's parameters and its `until` predicate: start from
/// `WaitForOptions::default()`.
#[non_exhaustive]
pub struct WaitForOptions<T> {
    /// Fails the wait on the first answer it accepts, checked before `until`.
    pub fail_when: Option<FailWhen<T>>,
    /// How long to wait for a match; `None` waits until the stream ends.
    pub timeout: Option<Duration>,
    pub watch: WatchOptions,
}

impl<T> Default for WaitForOptions<T> {
    fn default() -> Self {
        Self {
            fail_when: None,
            timeout: Some(DEFAULT_WAIT_FOR_TIMEOUT),
            watch: WatchOptions::default(),
        }
    }
}

impl<T> WaitForOptions<T> {
    pub fn fail_when(mut self, fail_when: impl FnMut(&T) -> bool + Send + 'static) -> Self {
        self.fail_when = Some(Box::new(fail_when));
        self
    }

    pub fn timeout(mut self, timeout: Duration) -> Self {
        self.timeout = Some(timeout);
        self
    }

    pub fn no_timeout(mut self) -> Self {
        self.timeout = None;
        self
    }

    pub fn max_backoff(mut self, max_backoff: Duration) -> Self {
        self.watch.max_backoff = max_backoff;
        self
    }

    pub fn on_disconnect(
        mut self,
        on_disconnect: impl Fn(&LiveError) + Send + Sync + 'static,
    ) -> Self {
        self.watch.on_disconnect = Some(Arc::new(on_disconnect));
        self
    }
}

impl<T> fmt::Debug for WaitForOptions<T> {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("WaitForOptions")
            .field("fail_when", &self.fail_when.is_some())
            .field("timeout", &self.timeout)
            .field("watch", &self.watch)
            .finish()
    }
}

/// Why a live read stopped, or dropped a connection.
#[derive(Debug)]
#[non_exhaustive]
pub enum LiveError {
    /// The read's own error: a client error, or what a drop's `on_disconnect` gets for a network
    /// error, 408, 429 or a server error.
    Api(ApiError),
    /// The stream closed for good: `not_live` with the status the read now answers, or
    /// `unreadable`.
    Closed { reason: String, status: Option<u16> },
    /// The stream ended without a `stream.closed` event.
    Ended,
    /// No bytes arrived for this long.
    Idle(Duration),
    /// A `stream.patch` event did not follow the event before it, or did not apply to its answer.
    OutOfSync(OutOfSyncError),
}

impl fmt::Display for LiveError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Api(error) => fmt::Display::fmt(error, formatter),
            Self::Closed {
                reason,
                status: Some(status),
            } => write!(formatter, "The stream closed: {reason} ({status})"),
            Self::Closed { reason, .. } => write!(formatter, "The stream closed: {reason}"),
            Self::Ended => formatter.write_str("The stream ended without a stream.closed event"),
            Self::Idle(idle) => {
                write!(formatter, "No bytes arrived for {} seconds", idle.as_secs())
            }
            Self::OutOfSync(error) => fmt::Display::fmt(error, formatter),
        }
    }
}

impl std::error::Error for LiveError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Api(error) => Some(error),
            Self::OutOfSync(error) => Some(error),
            _ => None,
        }
    }
}

impl From<ApiError> for LiveError {
    fn from(error: ApiError) -> Self {
        Self::Api(error)
    }
}

/// Why `watch` could not follow a `stream.patch` event: what `on_disconnect` gets before it
/// reconnects for a fresh snapshot.
#[derive(Debug)]
#[non_exhaustive]
pub enum OutOfSyncError {
    /// The patch came before any answer.
    NoAnswer,
    /// The patch's id is not one past the id of the event before it.
    Gap {
        id: Option<String>,
        previous: Option<String>,
    },
    /// The patch's data is not JSON.
    NotJson(serde_json::Error),
    /// The patch does not apply to the answer.
    DoesNotApply(PatchError),
}

impl fmt::Display for OutOfSyncError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NoAnswer => {
                formatter.write_str("The stream sent a stream.patch before any answer")
            }
            Self::Gap { id, previous } => write!(
                formatter,
                "The stream sent a stream.patch with id {} after the event with id {}",
                id.as_deref().unwrap_or("(none)"),
                previous.as_deref().unwrap_or("(none)"),
            ),
            Self::NotJson(_) => {
                formatter.write_str("The stream sent a stream.patch whose data is not JSON")
            }
            Self::DoesNotApply(_) => formatter
                .write_str("The stream sent a stream.patch that does not apply to its answer"),
        }
    }
}

impl std::error::Error for OutOfSyncError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::NotJson(error) => Some(error),
            Self::DoesNotApply(error) => Some(error),
            _ => None,
        }
    }
}

/// Why `wait_for` returned no answer.
#[derive(Debug)]
#[non_exhaustive]
pub enum WaitForError<T> {
    /// An answer `fail_when` accepted.
    FailWhen(T),
    /// No answer matched within the timeout.
    TimedOut(Duration),
    /// The read failed, or stopped being live before an answer matched.
    Live(LiveError),
}

impl<T> fmt::Display for WaitForError<T> {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::FailWhen(_) => formatter.write_str("An answer matched fail_when"),
            Self::TimedOut(timeout) => {
                write!(
                    formatter,
                    "No answer matched within {} seconds",
                    timeout.as_secs_f64()
                )
            }
            Self::Live(error) => fmt::Display::fmt(error, formatter),
        }
    }
}

impl<T: fmt::Debug> std::error::Error for WaitForError<T> {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Live(error) => Some(error),
            _ => None,
        }
    }
}

impl<T> From<LiveError> for WaitForError<T> {
    fn from(error: LiveError) -> Self {
        Self::Live(error)
    }
}

/// Stops a [`LiveStream`] from any thread or task.
#[derive(Clone, Debug)]
pub struct StopHandle(Arc<signal::Sender<bool>>);

impl StopHandle {
    /// Ends the stream and closes its connection; a loop waiting on it ends without an error.
    pub fn stop(&self) {
        self.0.send_replace(true);
    }
}

/// What `watch` returns: the read's answer now and each time it changes, until the stream closes
/// for good, is stopped or is dropped.
pub struct LiveStream<T> {
    answers: Pin<Box<dyn Stream<Item = Result<T, LiveError>> + Send>>,
    stop: StopHandle,
}

impl<T> LiveStream<T> {
    pub fn stop(&self) {
        self.stop.stop();
    }

    pub fn stop_handle(&self) -> StopHandle {
        self.stop.clone()
    }
}

impl<T> Stream for LiveStream<T> {
    type Item = Result<T, LiveError>;

    fn poll_next(mut self: Pin<&mut Self>, context: &mut Context<'_>) -> Poll<Option<Self::Item>> {
        self.answers.as_mut().poll_next(context)
    }
}

impl<T> fmt::Debug for LiveStream<T> {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.debug_struct("LiveStream").finish_non_exhaustive()
    }
}

/// The wait before reconnect `attempt`, given `jitter` between 0 and 1: up to a second (at most
/// `max_backoff`) for attempt 0, then 1 second doubling up to `max_backoff`, plus up to 25%.
pub(crate) fn backoff(attempt: u32, max_backoff: Duration, jitter: f64) -> Duration {
    let jitter = jitter.clamp(0.0, 1.0);
    if attempt == 0 {
        return max_backoff.min(Duration::from_secs(1)).mul_f64(jitter);
    }
    let base = max_backoff.min(Duration::from_secs(1 << (attempt - 1).min(32)));
    base + base.mul_f64(0.25 * jitter)
}

pub(crate) fn jitter() -> f64 {
    let bits = RandomState::new().build_hasher().finish() >> 11;
    bits as f64 / (1u64 << 53) as f64
}

pub(crate) fn watch<T, R, F>(
    http_client: &HttpClient,
    options: Option<RequestOptions>,
    live: WatchOptions,
    read: R,
) -> LiveStream<T>
where
    T: Send + 'static,
    R: Fn(HttpClient, Option<RequestOptions>) -> F + Send + Sync + 'static,
    F: Future<Output = Result<T, ApiError>> + Send + 'static,
{
    let (stop, stopped) = signal::channel(false);
    let state = State {
        stopped,
        read: LiveRead {
            config: http_client.config().clone(),
            read,
            options,
            transport: None,
        },
        live,
        attempt: 0,
        connected: None,
        pause: None,
        connection: None,
        done: false,
    };
    let answers = futures::stream::unfold(state, |mut state| async move {
        let answer = state.next().await?;
        Some((answer, state))
    })
    .fuse();
    LiveStream {
        answers: Box::pin(answers),
        stop: StopHandle(Arc::new(stop)),
    }
}

pub(crate) async fn wait_for<T>(
    mut answers: LiveStream<T>,
    mut until: impl FnMut(&T) -> bool,
    mut fail_when: Option<FailWhen<T>>,
    timeout: Option<Duration>,
) -> Result<T, WaitForError<T>> {
    let first_match = async {
        while let Some(answer) = answers.next().await {
            let answer = answer?;
            if fail_when
                .as_mut()
                .is_some_and(|fail_when| fail_when(&answer))
            {
                return Err(WaitForError::FailWhen(answer));
            }
            if until(&answer) {
                return Ok(answer);
            }
        }
        Err(WaitForError::Live(LiveError::Closed {
            reason: "not_live".to_string(),
            status: None,
        }))
    };
    match timeout {
        Some(timeout) => tokio::time::timeout(timeout, first_match)
            .await
            .unwrap_or(Err(WaitForError::TimedOut(timeout))),
        None => first_match.await,
    }
}

struct State<R> {
    stopped: signal::Receiver<bool>,
    read: LiveRead<R>,
    live: WatchOptions,
    attempt: u32,
    // When the current connection's event stream opened: a connect that fails or hangs has none, so
    // it never counts as a steady connection.
    connected: Option<Instant>,
    pause: Option<Duration>,
    connection: Option<Connection>,
    done: bool,
}

enum Opened<T> {
    Events(Connection),
    Answer(Result<T, ApiError>),
}

enum Event {
    Snapshot { data: String, id: Option<String> },
    Patch { data: String, id: Option<String> },
    Closed { reason: String, status: Option<u16> },
}

impl<T, R, F> State<R>
where
    R: Fn(HttpClient, Option<RequestOptions>) -> F,
    F: Future<Output = Result<T, ApiError>>,
{
    async fn next(&mut self) -> Option<Result<T, LiveError>> {
        let answer = self.step().await;
        if self.done {
            self.connection = None;
        }
        answer
    }

    async fn step(&mut self) -> Option<Result<T, LiveError>> {
        loop {
            if self.done || *self.stopped.borrow() {
                return None;
            }
            if let Some(pause) = self.pause.take() {
                until_stopped(&mut self.stopped, tokio::time::sleep(pause)).await?;
            }
            let Some(connection) = self.connection.as_mut() else {
                match until_stopped(&mut self.stopped, self.read.open()).await? {
                    Ok(Opened::Events(connection)) => {
                        self.connected = Some(Instant::now());
                        self.connection = Some(connection);
                    }
                    Ok(Opened::Answer(answer)) => {
                        self.done = true;
                        return Some(answer.map_err(LiveError::Api));
                    }
                    Err(error) => {
                        if let Some(error) = self.dropped(error) {
                            return Some(Err(error));
                        }
                    }
                }
                continue;
            };
            match until_stopped(&mut self.stopped, connection.next_event()).await? {
                Ok(Some(Event::Snapshot { data, id })) => {
                    connection.hold(&data, id);
                    return Some(self.answer(data.into_bytes()).await);
                }
                Ok(Some(Event::Patch { data, id })) => match connection.patch(&data, id) {
                    Ok(answer) => return Some(self.answer(answer).await),
                    Err(error) => {
                        if let Some(error) = self.dropped(LiveError::OutOfSync(error)) {
                            return Some(Err(error));
                        }
                    }
                },
                Ok(Some(Event::Closed { reason, status })) => {
                    self.connection = None;
                    if reason == "not_live"
                        && status.is_none_or(|status| (200..300).contains(&status))
                    {
                        self.done = true;
                        return None;
                    }
                    if reason == "not_live" || reason == "unreadable" {
                        self.done = true;
                        return Some(Err(LiveError::Closed { reason, status }));
                    }
                    self.reconnect();
                }
                Ok(None) => {
                    if let Some(error) = self.dropped(LiveError::Ended) {
                        return Some(Err(error));
                    }
                }
                Err(error) => {
                    if let Some(error) = self.dropped(error) {
                        return Some(Err(error));
                    }
                }
            }
        }
    }

    // The read's answer to a 200 carrying `body`; one it cannot parse ends the stream.
    async fn answer(&mut self, body: Vec<u8>) -> Result<T, LiveError> {
        let answer = self.read.replay(body).await;
        self.done = answer.is_err();
        answer.map_err(LiveError::Api)
    }

    // A drop reconnects, after `on_disconnect` sees it; any other error is final.
    fn dropped(&mut self, error: LiveError) -> Option<LiveError> {
        self.connection = None;
        if !is_drop(&error) {
            self.done = true;
            return Some(error);
        }
        if let Some(on_disconnect) = &self.live.on_disconnect {
            on_disconnect(&error);
        }
        self.reconnect();
        None
    }

    fn reconnect(&mut self) {
        if self
            .connected
            .take()
            .is_some_and(|connected| connected.elapsed() >= STEADY_CONNECTION)
        {
            self.attempt = 0;
        }
        self.pause = Some(backoff(self.attempt, self.live.max_backoff, jitter()));
        self.attempt = self.attempt.saturating_add(1);
    }
}

async fn until_stopped<F: Future>(
    stopped: &mut signal::Receiver<bool>,
    future: F,
) -> Option<F::Output> {
    tokio::select! {
        biased;
        () = stop_signal(stopped) => None,
        output = future => Some(output),
    }
}

async fn stop_signal(stopped: &mut signal::Receiver<bool>) {
    loop {
        let stop = *stopped.borrow_and_update();
        if stop || stopped.changed().await.is_err() {
            return;
        }
    }
}

fn is_drop(error: &LiveError) -> bool {
    match error {
        LiveError::Ended | LiveError::Idle(_) | LiveError::OutOfSync(_) => true,
        LiveError::Closed { .. } => false,
        LiveError::Api(ApiError::Network(error)) => !is_certificate_failure(error),
        LiveError::Api(error) => status_of(error).is_some_and(|status| {
            status >= 300 && (!(400..500).contains(&status) || status == 408 || status == 429)
        }),
    }
}

// A server certificate that fails verification: rustls' error, which the TLS stream wraps in an
// `io::Error`, whose `source` skips the error it wraps.
fn is_certificate_failure(error: &(dyn std::error::Error + 'static)) -> bool {
    let mut next = Some(error);
    while let Some(error) = next {
        if let Some(rustls::Error::InvalidCertificate(_)) = error.downcast_ref::<rustls::Error>() {
            return true;
        }
        let wrapped = error
            .downcast_ref::<std::io::Error>()
            .and_then(|io| io.get_ref());
        if wrapped.is_some_and(|wrapped| is_certificate_failure(wrapped)) {
            return true;
        }
        next = error.source();
    }
    false
}

// The status a generated error stands for: `Http` carries it, and each typed error is the one the
// generated `ApiError::from_response` makes for its status.
fn status_of(error: &ApiError) -> Option<u16> {
    if let ApiError::Http { status, .. } = error {
        return Some(*status);
    }
    (100..600)
        .find(|status| discriminant(&ApiError::from_response(*status, None)) == discriminant(error))
}

struct LiveRead<R> {
    config: ClientConfig,
    read: R,
    options: Option<RequestOptions>,
    transport: Option<HttpClient>,
}

impl<T, R, F> LiveRead<R>
where
    R: Fn(HttpClient, Option<RequestOptions>) -> F,
    F: Future<Output = Result<T, ApiError>>,
{
    async fn open(&mut self) -> Result<Opened<T>, LiveError> {
        let request = self.capture().await?;
        let url = request.url().as_str();
        let split = url[..url.find('?').unwrap_or(url.len())]
            .rfind('/')
            .unwrap_or(url.len());
        let (base_url, path) = url.split_at(split);
        let body = match request.body().and_then(|body| body.as_bytes()) {
            Some(bytes) => Some(serde_json::from_slice(bytes).map_err(ApiError::Serialization)?),
            None => None,
        };
        let mut headers = HashMap::new();
        for (name, value) in request.headers() {
            let value = value.to_str().map_err(|_| ApiError::InvalidHeader)?;
            headers.insert(name.as_str().to_string(), value.to_string());
        }
        headers.insert(ACCEPT.as_str().to_string(), EVENT_STREAM.to_string());
        let prefer = match headers.remove(PREFER) {
            Some(prefer) => format!("{prefer}, {PATCH_PREFERENCE}"),
            None => PATCH_PREFERENCE.to_string(),
        };
        headers.insert(PREFER.to_string(), prefer);
        let options = self.options.clone().unwrap_or_default();
        let options = RequestOptions {
            api_key: options.api_key,
            token: options.token,
            max_retries: Some(0),
            timeout_seconds: options.timeout_seconds,
            additional_headers: headers,
            ..RequestOptions::default()
        };

        let sent = self.transport()?.execute_stream_request_with_base_url(
            base_url,
            request.method().clone(),
            path,
            body,
            None,
            Some(options),
        );
        let mut body = idle(sent).await??;
        let mut start = Vec::new();
        while let Some(chunk) = idle(body.try_next()).await?? {
            start.extend_from_slice(&chunk);
            match start.iter().find(|byte| !byte.is_ascii_whitespace()) {
                Some(b'{' | b'[') => {
                    while let Some(chunk) = idle(body.try_next()).await?? {
                        start.extend_from_slice(&chunk);
                    }
                    return Ok(Opened::Answer(self.replay(start).await));
                }
                Some(_) => return Ok(Opened::Events(Connection::new(body, start))),
                None => {}
            }
        }
        Ok(Opened::Events(Connection::new(body, start)))
    }

    // The request the read builds, from the read itself.
    async fn capture(&self) -> Result<Request, ApiError> {
        let capture = Arc::new(Capture::default());
        let http_client = HttpClient::with_executor(capture.clone(), self.config.clone());
        let read = (self.read)(http_client, self.read_options()).await;
        let captured = capture.0.lock().ok().and_then(|mut request| request.take());
        match (captured, read) {
            (Some(request), _) => Ok(request),
            (None, Err(error)) => Err(error),
            (None, Ok(_)) => Err(ApiError::Configuration(
                "The read answered without sending a request".to_string(),
            )),
        }
    }

    // The read's answer to a 200 carrying `body`, parsed by the read.
    async fn replay(&self, body: Vec<u8>) -> Result<T, ApiError> {
        let response = http::Response::builder()
            .status(200)
            .header(CONTENT_TYPE, "application/json")
            .body(body)
            .map_err(|error| ApiError::Configuration(error.to_string()))?;
        let replay = Arc::new(Replay(Mutex::new(Some(Response::from(response)))));
        (self.read)(
            HttpClient::with_executor(replay, self.config.clone()),
            self.read_options(),
        )
        .await
    }

    // The caller's request options for a read that captures or replays rather than sends: with no
    // retries, since a retry there would only wait out the client's backoff before every connection.
    fn read_options(&self) -> Option<RequestOptions> {
        Some(RequestOptions {
            max_retries: Some(0),
            ..self.options.clone().unwrap_or_default()
        })
    }

    // The generated client the connections go through: the caller's configuration, over the
    // caller's reqwest client or one with no total timeout.
    fn transport(&mut self) -> Result<&HttpClient, ApiError> {
        if self.transport.is_none() {
            let client = match &self.config.reqwest_client {
                Some(client) => client.clone(),
                None => reqwest::Client::builder()
                    .user_agent(&self.config.user_agent)
                    .connect_timeout(self.config.timeout)
                    .build()
                    .map_err(ApiError::Network)?,
            };
            self.transport = Some(HttpClient::new(ClientConfig {
                reqwest_client: Some(client),
                ..self.config.clone()
            })?);
        }
        self.transport
            .as_ref()
            .ok_or_else(|| ApiError::Configuration("No live transport".to_string()))
    }
}

async fn idle<F: Future>(future: F) -> Result<F::Output, LiveError> {
    tokio::time::timeout(IDLE_TIMEOUT, future)
        .await
        .map_err(|_| LiveError::Idle(IDLE_TIMEOUT))
}

#[derive(Default)]
struct Capture(Mutex<Option<Request>>);

impl RequestExecutor for Capture {
    fn execute(
        &self,
        request: Request,
    ) -> BoxFuture<'_, Result<Response, Box<dyn std::error::Error + Send + Sync>>> {
        if let Ok(mut captured) = self.0.lock() {
            *captured = Some(request);
        }
        Box::pin(async { Err("captured, not sent".into()) })
    }
}

struct Replay(Mutex<Option<Response>>);

impl RequestExecutor for Replay {
    fn execute(
        &self,
        _request: Request,
    ) -> BoxFuture<'_, Result<Response, Box<dyn std::error::Error + Send + Sync>>> {
        let response = self.0.lock().ok().and_then(|mut response| response.take());
        Box::pin(async move { response.ok_or_else(|| "replayed once already".into()) })
    }
}

struct Connection {
    body: ByteStream,
    buffer: Vec<u8>,
    parser: EventParser,
    ended: bool,
    held: Option<Held>,
}

// The answer a connection's events built so far, and the id of the event that built it.
struct Held {
    answer: Value,
    id: Option<String>,
}

impl Connection {
    fn new(body: ByteStream, start: Vec<u8>) -> Self {
        Self {
            body,
            buffer: start,
            parser: EventParser::default(),
            ended: false,
            held: None,
        }
    }

    // A snapshot replaces the answer the patches after it apply to, whatever its id. One that is not
    // JSON holds nothing: the read's own parse of it ends the stream.
    fn hold(&mut self, data: &str, id: Option<String>) {
        self.held = serde_json::from_str::<Value>(data).ok().map(|mut answer| {
            if let Value::Object(members) = &mut answer {
                members.remove("event");
            }
            Held { answer, id }
        });
    }

    // The answer a `stream.patch` makes of the one before it, whose id it must follow by one.
    fn patch(&mut self, data: &str, id: Option<String>) -> Result<Vec<u8>, OutOfSyncError> {
        let operations: Value = serde_json::from_str(data).map_err(OutOfSyncError::NotJson)?;
        let held = self.held.as_mut().ok_or(OutOfSyncError::NoAnswer)?;
        if !follows(id.as_deref(), held.id.as_deref()) {
            return Err(OutOfSyncError::Gap {
                id,
                previous: held.id.clone(),
            });
        }
        held.answer =
            patch::apply_patch(&held.answer, &operations).map_err(OutOfSyncError::DoesNotApply)?;
        held.id = id;
        Ok(held.answer.to_string().into_bytes())
    }

    async fn next_event(&mut self) -> Result<Option<Event>, LiveError> {
        loop {
            while let Some(line) = self.next_line() {
                if let Some(event) = self.parser.feed(&line) {
                    return Ok(Some(event));
                }
            }
            if self.ended {
                return Ok(None);
            }
            match idle(self.body.try_next()).await?? {
                Some(chunk) => self.buffer.extend_from_slice(&chunk),
                None => self.ended = true,
            }
        }
    }

    // The next whole line, ended by CRLF, LF or CR. A CR at the end of the buffer waits for the
    // next chunk, which may start with its LF.
    fn next_line(&mut self) -> Option<String> {
        let end = self
            .buffer
            .iter()
            .position(|byte| *byte == b'\n' || *byte == b'\r')?;
        let length = match (self.buffer[end], self.buffer.get(end + 1)) {
            (b'\r', Some(b'\n')) => 2,
            (b'\r', None) if !self.ended => return None,
            _ => 1,
        };
        let line = String::from_utf8_lossy(&self.buffer[..end]).into_owned();
        self.buffer.drain(..end + length);
        Some(line)
    }
}

#[derive(Default)]
struct EventParser {
    name: String,
    data: Vec<String>,
    // The SSE last event id: an event without an `id` field keeps the one before it.
    id: Option<String>,
}

impl EventParser {
    fn feed(&mut self, line: &str) -> Option<Event> {
        if line.is_empty() {
            let name = std::mem::take(&mut self.name);
            let data = std::mem::take(&mut self.data);
            return if data.is_empty() {
                None
            } else {
                event(&name, data.join("\n"), self.id.clone())
            };
        }
        if line.starts_with(':') {
            return None;
        }
        let (field, value) = line.split_once(':').unwrap_or((line, ""));
        let value = value.strip_prefix(' ').unwrap_or(value);
        match field {
            "event" => self.name = value.to_string(),
            "data" => self.data.push(value.to_string()),
            "id" if !value.contains('\0') => self.id = Some(value.to_string()),
            _ => {}
        }
        None
    }
}

fn event(name: &str, data: String, id: Option<String>) -> Option<Event> {
    match name {
        SNAPSHOT_EVENT => Some(Event::Snapshot { data, id }),
        PATCH_EVENT => Some(Event::Patch { data, id }),
        CLOSED_EVENT => {
            let closed: serde_json::Value = serde_json::from_str(&data).unwrap_or_default();
            Some(Event::Closed {
                reason: closed
                    .get("reason")
                    .and_then(|reason| reason.as_str())
                    .unwrap_or("unknown")
                    .to_string(),
                status: closed
                    .get("status")
                    .and_then(|status| status.as_u64())
                    .and_then(|status| u16::try_from(status).ok()),
            })
        }
        _ => None,
    }
}

// Whether `id` is one past `previous`, both decimal integers.
fn follows(id: Option<&str>, previous: Option<&str>) -> bool {
    let number = |id: Option<&str>| {
        id.filter(|id| !id.is_empty() && id.bytes().all(|byte| byte.is_ascii_digit()))
            .and_then(|id| id.parse::<u64>().ok())
    };
    match (number(id), number(previous)) {
        (Some(id), Some(previous)) => id <= MAX_EVENT_ID && previous.checked_add(1) == Some(id),
        _ => false,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn backs_off_from_up_to_a_second_to_its_cap_with_up_to_a_quarter_of_jitter() {
        let max = DEFAULT_MAX_BACKOFF;
        assert_eq!(backoff(0, max, 0.0), Duration::ZERO);
        assert_eq!(backoff(0, max, 1.0), Duration::from_secs(1));
        assert_eq!(
            backoff(0, Duration::from_millis(400), 1.0),
            Duration::from_millis(400)
        );
        assert_eq!(backoff(1, max, 0.0), Duration::from_secs(1));
        assert_eq!(backoff(3, max, 0.0), Duration::from_secs(4));
        assert_eq!(backoff(3, max, 1.0), Duration::from_secs(5));
        assert_eq!(backoff(6, max, 0.0), max);
        assert_eq!(backoff(6, max, 1.0), max + max / 4);
        assert_eq!(backoff(u32::MAX, max, 0.0), max);
        assert!((0.0..1.0).contains(&jitter()));
    }

    #[tokio::test]
    async fn backs_off_until_a_connection_stays_open_30_seconds_answers_or_not() {
        let config = ClientConfig::default();
        let read = |_: HttpClient, _: Option<RequestOptions>| async {
            Err::<(), _>(ApiError::InvalidHeader)
        };
        let (_stop, stopped) = signal::channel(false);
        let mut state = State {
            stopped,
            read: LiveRead {
                config,
                read,
                options: None,
                transport: None,
            },
            live: WatchOptions::default(),
            attempt: 0,
            connected: None,
            pause: None,
            connection: None,
            done: false,
        };
        let mut pauses = Vec::new();
        for _ in 0..4 {
            state.reconnect();
            pauses.push(state.pause.take().unwrap());
        }
        assert!(pauses[0] <= Duration::from_secs(1), "{pauses:?}");
        for (pause, base) in pauses[1..].iter().zip([1, 2, 4]) {
            let base = Duration::from_secs(base);
            assert!(*pause >= base && *pause <= base + base / 4, "{pauses:?}");
        }

        state.connected = Some(Instant::now() - STEADY_CONNECTION);
        state.reconnect();
        assert!(state.pause.take().unwrap() <= Duration::from_secs(1));
        assert_eq!(state.attempt, 1);
    }

    #[test]
    fn reads_a_status_off_each_generated_error() {
        assert_eq!(status_of(&ApiError::from_response(404, None)), Some(404));
        assert_eq!(status_of(&ApiError::from_response(429, None)), Some(429));
        assert_eq!(status_of(&ApiError::from_response(408, None)), Some(408));
        assert_eq!(status_of(&ApiError::from_response(503, None)), Some(503));
        assert_eq!(status_of(&ApiError::InvalidHeader), None);
    }

    #[test]
    fn reconnects_on_a_drop_and_ends_on_any_other_error() {
        let api = |status| LiveError::Api(ApiError::from_response(status, None));
        for status in [408, 429, 500, 502, 503, 504] {
            assert!(is_drop(&api(status)), "{status}");
        }
        for status in [400, 401, 403, 404, 409, 422] {
            assert!(!is_drop(&api(status)), "{status}");
        }
        assert!(is_drop(&LiveError::Ended));
        assert!(is_drop(&LiveError::Idle(IDLE_TIMEOUT)));
        assert!(is_drop(&LiveError::OutOfSync(OutOfSyncError::NoAnswer)));
        assert!(!is_drop(&LiveError::Api(ApiError::InvalidHeader)));
        assert!(!is_drop(&LiveError::Closed {
            reason: "unreadable".to_string(),
            status: None
        }));
    }

    #[test]
    fn parses_events_across_lines_comments_and_line_endings() {
        let mut parser = EventParser::default();
        let lines = [
            ": keep-alive",
            "event: stream.snapshot",
            "data: {\"a\":",
            "data: 1}",
            "",
        ];
        let events: Vec<_> = lines.iter().filter_map(|line| parser.feed(line)).collect();
        assert!(
            matches!(events.as_slice(), [Event::Snapshot { data, id: None }] if data == "{\"a\":\n1}")
        );

        let closed = [
            "event: stream.closed",
            "data: {\"reason\":\"not_live\",\"status\":403}",
            "",
        ];
        let events: Vec<_> = closed.iter().filter_map(|line| parser.feed(line)).collect();
        assert!(matches!(
            events.as_slice(),
            [Event::Closed { reason, status: Some(403) }] if reason == "not_live"
        ));
    }

    #[test]
    fn keeps_the_last_event_id_for_an_event_without_one_and_ignores_one_with_a_nul() {
        let mut parser = EventParser::default();
        let lines = [
            "id: 1",
            "event: stream.snapshot",
            "data: {}",
            "",
            "event: stream.patch",
            "data: []",
            "",
            "id: 2\0",
            "event: stream.patch",
            "data: []",
            "",
            "id: 3",
            "event: stream.patch",
            "data: []",
            "",
        ];

        let ids: Vec<_> = lines
            .iter()
            .filter_map(|line| parser.feed(line))
            .map(|event| match event {
                Event::Snapshot { id, .. } | Event::Patch { id, .. } => id,
                Event::Closed { .. } => None,
            })
            .collect();

        let id = |id: &str| Some(id.to_string());
        assert_eq!(ids, [id("1"), id("1"), id("1"), id("3")]);
    }

    #[test]
    fn a_patch_follows_only_the_event_one_before_it() {
        assert!(follows(Some("2"), Some("1")));
        assert!(follows(Some("10"), Some("09")));
        assert!(follows(Some("9007199254740991"), Some("9007199254740990")));
        for (id, previous) in [
            (Some("3"), Some("1")),
            (Some("1"), Some("1")),
            (Some("1"), Some("2")),
            (None, Some("1")),
            (Some("2"), None),
            (Some(""), Some("1")),
            (Some("+2"), Some("1")),
            (Some("2.0"), Some("1")),
            (Some("9007199254740992"), Some("9007199254740991")),
            (Some("18446744073709551616"), Some("18446744073709551615")),
        ] {
            assert!(!follows(id, previous), "{id:?} after {previous:?}");
        }
    }

    #[test]
    fn says_why_a_patch_is_out_of_sync() {
        let messages = [
            (
                OutOfSyncError::NoAnswer,
                "The stream sent a stream.patch before any answer",
            ),
            (
                OutOfSyncError::Gap {
                    id: Some("3".to_string()),
                    previous: None,
                },
                "The stream sent a stream.patch with id 3 after the event with id (none)",
            ),
        ];
        for (error, message) in messages {
            assert_eq!(LiveError::OutOfSync(error).to_string(), message);
        }
    }
}
