//! The live runtime against a local event stream server: what `watch` yields, when it reconnects and
//! when it ends, the JSON Patch updates it applies, `wait_for`, and that stopping or dropping a
//! stream closes its connection.

mod common;

use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use common::{closed, numbered, patch, snapshot, Reply, Server};
use futures::StreamExt;
use tokio::net::TcpListener;
use tokio_rustls::rustls;
use tokio_rustls::rustls::pki_types::PrivatePkcs8KeyDer;
use tokio_rustls::TlsAcceptor;
use whop_sdk::live::{
    LiveError, LiveStream, OutOfSyncError, WaitForError, WaitForOptions, WatchOptions,
};
use whop_sdk::{
    ApiClientBuilder, ApiError, RequestOptions, RetrieveTimeSeriesResponse,
    StatsTimeSeriesRetrieveQueryRequest, Whop,
};

const ONE: &str = r#"{"data":{"points":[{"timestamp":1,"value":1.5}]}}"#;
const TWO: &str =
    r#"{"data":{"points":[{"timestamp":1,"value":1.5},{"timestamp":2,"value":2.5}]}}"#;
const SOON: Duration = Duration::from_secs(5);
const KEEP_ALIVE: &str = ": keep-alive\n\n";
const PATCH_PREFERENCE: &str = r#"stream-patch="application/json-patch+json""#;

fn client(server: &Server) -> Whop {
    ApiClientBuilder::new(server.url())
        .token("whop-token")
        .max_retries(0)
        .build()
        .unwrap()
}

fn request() -> StatsTimeSeriesRetrieveQueryRequest {
    StatsTimeSeriesRetrieveQueryRequest {
        from: "2026-11-01".to_string(),
        to: "2026-11-30".to_string(),
        ..Default::default()
    }
}

fn immediately() -> WatchOptions {
    WatchOptions::default().max_backoff(Duration::ZERO)
}

fn watch(whop: &Whop, live: WatchOptions) -> LiveStream<RetrieveTimeSeriesResponse> {
    whop.stats.time_series.watch("gmv", &request(), None, live)
}

fn points(answer: Option<Result<RetrieveTimeSeriesResponse, LiveError>>) -> usize {
    answer
        .expect("an answer")
        .expect("not an error")
        .data
        .points
        .len()
}

fn drops() -> (WatchOptions, Arc<Mutex<Vec<String>>>) {
    let seen = Arc::new(Mutex::new(Vec::new()));
    let record = seen.clone();
    let live =
        immediately().on_disconnect(move |error| record.lock().unwrap().push(error.to_string()));
    (live, seen)
}

// The drops a watch reports, each at the (paused) time it was reported.
fn timed_drops() -> (WatchOptions, Arc<Mutex<Vec<tokio::time::Instant>>>) {
    let drops = Arc::new(Mutex::new(Vec::new()));
    let record = drops.clone();
    let live = WatchOptions::default()
        .max_backoff(Duration::from_secs(60))
        .on_disconnect(move |_| record.lock().unwrap().push(tokio::time::Instant::now()));
    (live, drops)
}

fn gaps(drops: &[tokio::time::Instant]) -> Vec<Duration> {
    drops.windows(2).map(|pair| pair[1] - pair[0]).collect()
}

#[tokio::test(start_paused = true)]
async fn backs_off_further_after_each_connect_that_hangs_until_the_idle_cap() {
    let server = Server::start(vec![Reply::Silent; 5]).await;
    let (live, drops) = timed_drops();
    let mut answers = watch(&client(&server), live);

    let _ = tokio::time::timeout(Duration::from_secs(300), answers.next()).await;

    let drops = drops.lock().unwrap().clone();
    assert!(drops.len() >= 5, "{drops:?}");
    let gaps = gaps(&drops);
    assert!(gaps[2] >= Duration::from_secs(47), "{gaps:?}");
    assert!(gaps[3] >= Duration::from_secs(49), "{gaps:?}");
}

#[tokio::test(start_paused = true)]
async fn starts_the_backoff_over_after_a_connection_that_stayed_open_30_seconds() {
    let keep_alive = ": keep-alive\n\n";
    let server = Server::start(vec![
        Reply::Silent,
        Reply::Silent,
        Reply::Silent,
        Reply::held(&[keep_alive]),
        Reply::Silent,
    ])
    .await;
    let (live, drops) = timed_drops();
    let mut answers = watch(&client(&server), live);

    let _ = tokio::time::timeout(Duration::from_secs(300), answers.next()).await;

    let drops = drops.lock().unwrap().clone();
    assert!(drops.len() >= 5, "{drops:?}");
    let gaps = gaps(&drops);
    assert!(gaps[2] >= Duration::from_secs(47), "{gaps:?}");
    assert!(gaps[3] <= Duration::from_secs(46), "{gaps:?}");
}

#[tokio::test]
async fn yields_each_snapshot_as_the_reads_answer_and_ends_when_the_read_stops_being_live() {
    let server = Server::start(vec![Reply::events(&[
        &snapshot(ONE),
        &snapshot(TWO),
        &closed("not_live", None),
    ])])
    .await;
    let whop = client(&server);
    let mut answers = watch(&whop, immediately());

    assert_eq!(points(answers.next().await), 1);
    assert_eq!(points(answers.next().await), 2);
    assert!(answers.next().await.is_none());
    assert_eq!(server.requests().len(), 1);
}

#[tokio::test]
async fn sends_the_reads_request_with_its_auth_asking_for_the_event_stream() {
    let server = Server::start(vec![Reply::events(&[
        &snapshot(ONE),
        &closed("not_live", Some(200)),
    ])])
    .await;
    let whop = client(&server);
    let options = RequestOptions::new().token("per-request").max_retries(5);
    let mut answers = whop
        .stats
        .time_series
        .watch("gmv", &request(), Some(options), immediately());

    assert_eq!(points(answers.next().await), 1);
    assert!(answers.next().await.is_none());
    let [sent] = server.requests().try_into().unwrap();
    assert_eq!(sent.method, "GET");
    assert_eq!(
        sent.target,
        "/api/v1/stats/time_series/gmv?from=2026-11-01&to=2026-11-30"
    );
    assert_eq!(sent.header("accept"), Some("text/event-stream"));
    assert_eq!(sent.header("prefer"), Some(PATCH_PREFERENCE));
    assert_eq!(sent.header("authorization"), Some("Bearer per-request"));
    assert!(sent.header("api-version-date").is_some());
}

#[tokio::test]
async fn connects_without_waiting_out_the_clients_retries() {
    let server = Server::start(vec![Reply::events(&[
        &snapshot(ONE),
        &closed("not_live", None),
    ])])
    .await;
    let whop = ApiClientBuilder::new(server.url())
        .token("whop-token")
        .max_retries(3)
        .build()
        .unwrap();
    let mut answers = watch(&whop, immediately());

    let first = tokio::time::timeout(Duration::from_secs(1), answers.next())
        .await
        .expect("the first answer, with no retry backoff before the connection");
    assert_eq!(points(first), 1);
    assert_eq!(server.requests().len(), 1);
}

#[tokio::test]
async fn reconnects_after_a_reconnect_close_without_reporting_a_drop() {
    let server = Server::start(vec![
        Reply::events(&[&snapshot(ONE), &closed("reconnect", None)]),
        Reply::events(&[&snapshot(TWO), &closed("not_live", None)]),
    ])
    .await;
    let whop = client(&server);
    let (live, seen) = drops();
    let mut answers = watch(&whop, live);

    assert_eq!(points(answers.next().await), 1);
    assert_eq!(points(answers.next().await), 2);
    assert!(answers.next().await.is_none());
    assert!(seen.lock().unwrap().is_empty());
    assert_eq!(server.requests().len(), 2);
}

#[tokio::test]
async fn counts_a_stream_that_ends_without_a_close_as_a_drop() {
    let server = Server::start(vec![
        Reply::events(&[&snapshot(ONE)]),
        Reply::events(&[&snapshot(TWO), &closed("not_live", None)]),
    ])
    .await;
    let whop = client(&server);
    let (live, seen) = drops();
    let mut answers = watch(&whop, live);

    assert_eq!(points(answers.next().await), 1);
    assert_eq!(points(answers.next().await), 2);
    assert!(answers.next().await.is_none());
    assert_eq!(
        *seen.lock().unwrap(),
        ["The stream ended without a stream.closed event"]
    );
}

#[tokio::test]
async fn counts_a_stream_that_ends_before_its_first_byte_as_a_drop() {
    let server = Server::start(vec![
        Reply::events(&[]),
        Reply::events(&[&snapshot(ONE), &closed("not_live", None)]),
    ])
    .await;
    let whop = client(&server);
    let (live, seen) = drops();
    let mut answers = watch(&whop, live);

    assert_eq!(points(answers.next().await), 1);
    assert!(answers.next().await.is_none());
    assert_eq!(
        *seen.lock().unwrap(),
        ["The stream ended without a stream.closed event"]
    );
}

#[tokio::test]
async fn reconnects_after_a_client_error_the_server_retries_and_a_server_error() {
    let server = Server::start(vec![
        Reply::status(429, r#"{"error":{"message":"slow down"}}"#),
        Reply::status(408, r#"{"error":{"message":"too slow"}}"#),
        Reply::status(503, r#"{"error":{"message":"unavailable"}}"#),
        Reply::events(&[&snapshot(ONE), &closed("not_live", None)]),
    ])
    .await;
    let whop = client(&server);
    let (live, seen) = drops();
    let mut answers = watch(&whop, live);

    assert_eq!(points(answers.next().await), 1);
    assert!(answers.next().await.is_none());
    let seen = seen.lock().unwrap();
    assert_eq!(seen.len(), 3, "{seen:?}");
    assert!(seen[0].starts_with("TooManyRequestsError"), "{seen:?}");
}

#[tokio::test]
async fn reconnects_when_a_connection_closes_before_its_response() {
    let server = Server::start(vec![
        Reply::Hangup,
        Reply::events(&[&snapshot(ONE), &closed("not_live", None)]),
    ])
    .await;
    let whop = client(&server);
    let (live, seen) = drops();
    let mut answers = watch(&whop, live);

    assert_eq!(points(answers.next().await), 1);
    assert!(answers.next().await.is_none());
    assert_eq!(seen.lock().unwrap().len(), 1);
    assert_eq!(server.requests().len(), 2);
}

#[tokio::test]
async fn ends_with_the_reads_network_error_for_a_server_certificate_that_fails_verification() {
    let certified =
        rcgen::generate_simple_self_signed(vec!["127.0.0.1".to_string(), "localhost".to_string()])
            .unwrap();
    let key = PrivatePkcs8KeyDer::from(certified.key_pair.serialize_der());
    // Test-only server on ring, the provider this crate builds with; rustls 0.23.48 deprecated it.
    #[allow(deprecated)]
    let tls = rustls::ServerConfig::builder_with_provider(Arc::new(
        rustls::crypto::ring::default_provider(),
    ))
    .with_safe_default_protocol_versions()
    .unwrap()
    .with_no_client_auth()
    .with_single_cert(vec![certified.cert.der().clone()], key.into())
    .unwrap();
    let acceptor = TlsAcceptor::from(Arc::new(tls));
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let address = listener.local_addr().unwrap();
    let handshakes = Arc::new(AtomicUsize::new(0));
    let counted = handshakes.clone();
    tokio::spawn(async move {
        while let Ok((socket, _)) = listener.accept().await {
            counted.fetch_add(1, Ordering::SeqCst);
            let _ = acceptor.accept(socket).await;
        }
    });
    let whop = ApiClientBuilder::new(format!("https://{address}/api/v1"))
        .token("whop-token")
        .max_retries(0)
        .build()
        .unwrap();
    let (live, seen) = drops();
    let mut answers = watch(&whop, live);

    let failed = tokio::time::timeout(SOON, answers.next()).await.unwrap();
    assert!(
        matches!(failed, Some(Err(LiveError::Api(ApiError::Network(_))))),
        "{failed:?}"
    );
    assert!(answers.next().await.is_none());
    assert_eq!(handshakes.load(Ordering::SeqCst), 1);
    assert!(
        seen.lock().unwrap().is_empty(),
        "{:?}",
        seen.lock().unwrap()
    );
}

#[tokio::test]
async fn ends_with_the_reads_own_error_for_any_other_client_error() {
    let server = Server::start(vec![
        Reply::status(
            404,
            r#"{"error":{"message":"no such metric"}}"#
        );
        2
    ])
    .await;
    let whop = client(&server);
    let mut answers = watch(&whop, immediately());

    let read = whop
        .stats
        .time_series
        .retrieve("gmv", &request(), None)
        .await
        .unwrap_err();
    let watched = answers.next().await;

    assert!(matches!(read, ApiError::NotFoundError { .. }), "{read:?}");
    let Some(Err(LiveError::Api(watched))) = watched else {
        panic!("{watched:?}");
    };
    assert_eq!(format!("{watched:?}"), format!("{read:?}"));
    assert!(answers.next().await.is_none());
}

#[tokio::test]
async fn ends_with_the_close_when_the_stream_closes_for_good() {
    for (reason, status) in [("not_live", Some(403)), ("unreadable", None)] {
        let server = Server::start(vec![Reply::events(&[
            &snapshot(ONE),
            &closed(reason, status),
        ])])
        .await;
        let whop = client(&server);
        let mut answers = watch(&whop, immediately());

        assert_eq!(points(answers.next().await), 1);
        let ended = answers.next().await;
        assert!(
            matches!(&ended, Some(Err(LiveError::Closed { reason: got, status: got_status })) if got == reason && *got_status == status),
            "{ended:?}"
        );
        assert!(answers.next().await.is_none());
    }
}

#[tokio::test]
async fn yields_a_plain_answer_once_then_ends() {
    let server = Server::start(vec![Reply::status(200, TWO)]).await;
    let whop = client(&server);
    let mut answers = watch(&whop, immediately());

    assert_eq!(points(answers.next().await), 2);
    assert!(answers.next().await.is_none());
    assert_eq!(server.requests().len(), 1);
}

#[tokio::test]
async fn ends_with_the_reads_parse_error_for_a_snapshot_it_cannot_read() {
    let server = Server::start(vec![Reply::held(&[&snapshot(
        r#"{"data":"not a series"}"#,
    )])])
    .await;
    let whop = client(&server);
    let mut answers = watch(&whop, immediately());

    let failed = answers.next().await;
    assert!(
        matches!(
            failed,
            Some(Err(LiveError::Api(ApiError::Serialization(_))))
        ),
        "{failed:?}"
    );
    assert!(answers.next().await.is_none());
    assert!(server.closed(0, SOON).await);
}

#[tokio::test]
async fn stop_from_another_task_ends_a_loop_waiting_between_events_and_closes_the_connection() {
    let server = Server::start(vec![Reply::held(&[&snapshot(ONE)])]).await;
    let whop = client(&server);
    let mut answers = watch(&whop, immediately());
    let stop = answers.stop_handle();

    let looping = tokio::spawn(async move {
        let mut seen = 0;
        while let Some(answer) = answers.next().await {
            answer.unwrap();
            seen += 1;
        }
        seen
    });
    tokio::time::sleep(Duration::from_millis(200)).await;
    tokio::spawn(async move { stop.stop() });

    assert_eq!(
        tokio::time::timeout(SOON, looping).await.unwrap().unwrap(),
        1
    );
    assert!(server.closed(0, SOON).await);
    assert_eq!(server.requests().len(), 1, "stopping never reconnects");
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn stop_from_another_thread_ends_a_loop_waiting_between_events() {
    let server = Server::start(vec![Reply::held(&[&snapshot(ONE)])]).await;
    let whop = client(&server);
    let mut answers = watch(&whop, immediately());
    let stop = answers.stop_handle();

    assert_eq!(points(answers.next().await), 1);
    let stopping = std::thread::spawn(move || {
        std::thread::sleep(Duration::from_millis(200));
        stop.stop();
    });

    assert!(tokio::time::timeout(SOON, answers.next())
        .await
        .unwrap()
        .is_none());
    stopping.join().unwrap();
    assert!(server.closed(0, SOON).await);
}

#[tokio::test]
async fn dropping_the_stream_closes_its_connection() {
    let server = Server::start(vec![Reply::held(&[&snapshot(ONE)])]).await;
    let whop = client(&server);
    let mut answers = watch(&whop, immediately());

    assert_eq!(points(answers.next().await), 1);
    drop(answers);

    assert!(server.closed(0, SOON).await);
}

#[tokio::test]
async fn a_stream_stopped_before_it_is_polled_sends_nothing() {
    let server = Server::start(vec![Reply::held(&[&snapshot(ONE)])]).await;
    let whop = client(&server);
    let mut answers = watch(&whop, immediately());

    answers.stop();

    assert!(answers.next().await.is_none());
    assert!(server.requests().is_empty());
}

// A one-point series whose point is at `timestamp`.
fn at(timestamp: i64) -> String {
    format!(r#"{{"data":{{"points":[{{"timestamp":{timestamp},"value":1.5}}]}}}}"#)
}

fn series(answer: &RetrieveTimeSeriesResponse) -> Vec<(i64, Option<f64>)> {
    answer
        .data
        .points
        .iter()
        .map(|point| (point.timestamp, point.value))
        .collect()
}

async fn all_series(
    answers: LiveStream<RetrieveTimeSeriesResponse>,
) -> Vec<Vec<(i64, Option<f64>)>> {
    answers
        .map(|answer| series(&answer.expect("not an error")))
        .collect()
        .await
}

// What each drop a watch reports was: a patch it could not follow, one that did not apply, or other.
fn out_of_sync_drops() -> (WatchOptions, Arc<Mutex<Vec<&'static str>>>) {
    let seen = Arc::new(Mutex::new(Vec::new()));
    let record = seen.clone();
    let live = immediately().on_disconnect(move |error| {
        record.lock().unwrap().push(match error {
            LiveError::OutOfSync(OutOfSyncError::DoesNotApply(_)) => "does not apply",
            LiveError::OutOfSync(_) => "out of sync",
            _ => "other",
        })
    });
    (live, seen)
}

#[tokio::test]
async fn asks_every_connection_for_patches_and_keeps_any_preference_the_read_sends() {
    let server = Server::start(vec![
        Reply::events(&[&snapshot(ONE), &closed("reconnect", None)]),
        Reply::events(&[&snapshot(TWO), &closed("not_live", None)]),
    ])
    .await;
    let whop = client(&server);
    let options = RequestOptions::new().additional_header("Prefer", "respond-async");

    let answers = all_series(whop.stats.time_series.watch(
        "gmv",
        &request(),
        Some(options),
        immediately(),
    ))
    .await;

    assert_eq!(answers.len(), 2);
    let preferences: Vec<_> = server
        .requests()
        .iter()
        .map(|sent| sent.header("prefer").map(str::to_string))
        .collect();
    let preference = Some(format!("respond-async, {PATCH_PREFERENCE}"));
    assert_eq!(preferences, [preference.clone(), preference]);
}

#[tokio::test]
async fn yields_each_patchs_whole_answer_as_it_yields_a_snapshot() {
    let server = Server::start(vec![Reply::events(&[
        &numbered(1, &snapshot(&at(1))),
        &patch(
            2,
            r#"[{"op":"replace","path":"/data/points/0/value","value":2.5}]"#,
        ),
        KEEP_ALIVE,
        &patch(
            3,
            r#"[{"op":"add","path":"/data/points/-","value":{"timestamp":3,"value":4}}]"#,
        ),
        &closed("not_live", Some(200)),
    ])])
    .await;

    let answers = all_series(watch(&client(&server), immediately())).await;

    assert_eq!(
        answers,
        [
            vec![(1, Some(1.5))],
            vec![(1, Some(2.5))],
            vec![(1, Some(2.5)), (3, Some(4.0))],
        ]
    );
}

#[tokio::test]
async fn applies_every_operation_add_remove_replace_move_copy_and_test() {
    let operations = r#"[
        {"op":"test","path":"/data/points/0/timestamp","value":1},
        {"op":"copy","from":"/data/points/0","path":"/data/points/-"},
        {"op":"replace","path":"/data/points/1/timestamp","value":2},
        {"op":"add","path":"/data/data_as_of","value":"usd"},
        {"op":"move","from":"/data/data_as_of","path":"/data/currency"},
        {"op":"remove","path":"/data/points/0"}
    ]"#
    .replace(char::is_whitespace, "");
    let server = Server::start(vec![Reply::events(&[
        &numbered(1, &snapshot(&at(1))),
        &patch(2, &operations),
        &closed("not_live", Some(200)),
    ])])
    .await;
    let mut answers = watch(&client(&server), immediately());

    answers.next().await.unwrap().unwrap();
    let patched = answers.next().await.unwrap().unwrap();

    assert_eq!(series(&patched), [(2, Some(1.5))]);
    assert_eq!(patched.data.currency.as_deref(), Some("usd"));
    assert_eq!(patched.data.data_as_of, None);
    assert!(answers.next().await.is_none());
}

#[tokio::test]
async fn takes_a_snapshot_mid_stream_as_the_whole_answer_and_applies_the_patches_after_it_to_it() {
    let server = Server::start(vec![Reply::events(&[
        &numbered(1, &snapshot(&at(1))),
        &patch(
            2,
            r#"[{"op":"replace","path":"/data/points/0/value","value":2}]"#,
        ),
        &numbered(3, &snapshot(&at(3))),
        &patch(
            4,
            r#"[{"op":"replace","path":"/data/points/0/value","value":9}]"#,
        ),
        &closed("not_live", Some(200)),
    ])])
    .await;

    let answers = all_series(watch(&client(&server), immediately())).await;

    assert_eq!(
        answers,
        [
            vec![(1, Some(1.5))],
            vec![(1, Some(2.0))],
            vec![(3, Some(1.5))],
            vec![(3, Some(9.0))],
        ]
    );
}

#[tokio::test]
async fn reconnects_for_a_fresh_snapshot_when_a_patch_does_not_follow_the_event_before_it() {
    let replace = r#"[{"op":"replace","path":"/data/points/0/value","value":2}]"#;
    let cases = [
        (
            "skips an id",
            vec![numbered(1, &snapshot(&at(1))), patch(3, replace)],
        ),
        (
            "repeats an id",
            vec![numbered(1, &snapshot(&at(1))), patch(1, replace)],
        ),
        (
            "has no id",
            vec![
                numbered(1, &snapshot(&at(1))),
                format!("event: stream.patch\ndata: {replace}\n\n"),
            ],
        ),
        ("comes before any snapshot", vec![patch(1, replace)]),
        (
            "is not JSON",
            vec![
                numbered(1, &snapshot(&at(1))),
                "id: 2\nevent: stream.patch\ndata: [{\n\n".to_string(),
            ],
        ),
    ];
    for (name, frames) in cases {
        let frames: Vec<&str> = frames.iter().map(String::as_str).collect();
        let server = Server::start(vec![
            Reply::held(&frames),
            Reply::events(&[
                &numbered(5, &snapshot(&at(5))),
                &closed("not_live", Some(200)),
            ]),
        ])
        .await;
        let (live, seen) = out_of_sync_drops();

        let answers = all_series(watch(&client(&server), live)).await;

        assert_eq!(answers.last(), Some(&vec![(5, Some(1.5))]), "{name}");
        assert!(
            !answers.contains(&vec![(1, Some(2.0))]),
            "{name}: {answers:?}"
        );
        assert_eq!(*seen.lock().unwrap(), ["out of sync"], "{name}");
        assert_eq!(server.requests().len(), 2, "{name}");
        assert!(server.closed(0, SOON).await, "{name}");
    }
}

#[tokio::test]
async fn reconnects_for_a_fresh_snapshot_when_a_patch_does_not_apply() {
    let cases = [
        (
            "a path that does not exist",
            r#"[{"op":"remove","path":"/data/missing"}]"#,
        ),
        (
            "a test that fails",
            r#"[{"op":"test","path":"/data/points/0/timestamp","value":2}]"#,
        ),
        (
            "data that is not an array of operations",
            r#"{"op":"remove","path":"/data"}"#,
        ),
    ];
    for (name, operations) in cases {
        let server = Server::start(vec![
            Reply::held(&[&numbered(1, &snapshot(&at(1))), &patch(2, operations)]),
            Reply::events(&[
                &numbered(5, &snapshot(&at(5))),
                &closed("not_live", Some(200)),
            ]),
        ])
        .await;
        let (live, seen) = out_of_sync_drops();

        let answers = all_series(watch(&client(&server), live)).await;

        assert_eq!(
            answers,
            [vec![(1, Some(1.5))], vec![(5, Some(1.5))]],
            "{name}"
        );
        assert_eq!(*seen.lock().unwrap(), ["does not apply"], "{name}");
    }
}

#[tokio::test]
async fn keeps_working_with_a_server_that_never_honors_the_preference_whatever_its_snapshots_ids() {
    let server = Server::start(vec![Reply::events(&[
        &numbered(100, &snapshot(&at(100))),
        &numbered(250, &snapshot(&at(250))),
        KEEP_ALIVE,
        &numbered(240, &snapshot(&at(240))),
        &closed("not_live", Some(200)),
    ])])
    .await;
    let (live, seen) = out_of_sync_drops();

    let answers = all_series(watch(&client(&server), live)).await;

    assert_eq!(
        answers,
        [
            vec![(100, Some(1.5))],
            vec![(250, Some(1.5))],
            vec![(240, Some(1.5))],
        ]
    );
    assert!(seen.lock().unwrap().is_empty());
    assert_eq!(server.requests().len(), 1);
}

#[tokio::test]
async fn wait_for_matches_a_patched_answer() {
    let server = Server::start(vec![Reply::held(&[
        &numbered(1, &snapshot(&at(1))),
        &patch(
            2,
            r#"[{"op":"replace","path":"/data/points/0/value","value":7}]"#,
        ),
    ])])
    .await;
    let whop = client(&server);

    let found = whop
        .stats
        .time_series
        .wait_for(
            "gmv",
            &request(),
            None,
            |series| series.data.points[0].value == Some(7.0),
            WaitForOptions::default(),
        )
        .await
        .unwrap();

    assert_eq!(series(&found), [(1, Some(7.0))]);
    assert!(server.closed(0, SOON).await);
}

#[tokio::test]
async fn wait_for_returns_the_first_answer_until_accepts_and_closes_its_connection() {
    let server = Server::start(vec![Reply::held(&[&snapshot(ONE), &snapshot(TWO)])]).await;
    let whop = client(&server);

    let answer = whop
        .stats
        .time_series
        .wait_for(
            "gmv",
            &request(),
            None,
            |series| series.data.points.len() == 2,
            WaitForOptions::default(),
        )
        .await
        .unwrap();

    assert_eq!(answer.data.points.len(), 2);
    assert!(server.closed(0, SOON).await);
}

#[tokio::test]
async fn wait_for_fails_on_the_first_answer_fail_when_accepts() {
    let server = Server::start(vec![Reply::held(&[&snapshot(ONE), &snapshot(TWO)])]).await;
    let whop = client(&server);

    let failed = whop
        .stats
        .time_series
        .wait_for(
            "gmv",
            &request(),
            None,
            |series| series.data.points.len() == 2,
            WaitForOptions::default()
                .fail_when(|series: &RetrieveTimeSeriesResponse| !series.data.points.is_empty()),
        )
        .await;

    assert!(
        matches!(&failed, Err(WaitForError::FailWhen(series)) if series.data.points.len() == 1),
        "{failed:?}"
    );
    assert!(server.closed(0, SOON).await);
}

#[tokio::test]
async fn wait_for_times_out_and_closes_its_connection() {
    let server = Server::start(vec![Reply::held(&[&snapshot(ONE)])]).await;
    let whop = client(&server);

    let failed = whop
        .stats
        .time_series
        .wait_for(
            "gmv",
            &request(),
            None,
            |_| false,
            WaitForOptions::default().timeout(Duration::from_millis(300)),
        )
        .await;

    assert!(
        matches!(failed, Err(WaitForError::TimedOut(timeout)) if timeout == Duration::from_millis(300))
    );
    assert!(server.closed(0, SOON).await);
}

#[tokio::test]
async fn wait_for_fails_when_the_read_stops_being_live_before_a_match_or_fails_itself() {
    let server = Server::start(vec![
        Reply::events(&[&snapshot(ONE), &closed("not_live", None)]),
        Reply::status(403, r#"{"error":{"message":"not yours"}}"#),
    ])
    .await;
    let whop = client(&server);
    let request = request();
    let wait = || {
        whop.stats
            .time_series
            .wait_for("gmv", &request, None, |_| false, WaitForOptions::default())
    };

    let ended = wait().await;
    let forbidden = wait().await;

    assert!(
        matches!(&ended, Err(WaitForError::Live(LiveError::Closed { reason, status: None })) if reason == "not_live"),
        "{ended:?}"
    );
    assert!(
        matches!(
            forbidden,
            Err(WaitForError::Live(LiveError::Api(
                ApiError::ForbiddenError { .. }
            )))
        ),
        "{forbidden:?}"
    );
}
