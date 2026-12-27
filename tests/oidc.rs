//! The OIDC helper through the client it authenticates: where a token is exchanged, when it is
//! renewed, and what a request does when an exchange fails.

use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use chrono::Utc;
use futures::FutureExt;
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::TcpListener;
use tokio::sync::Semaphore;
use whop_sdk::oidc::{IdentityToken, OidcError, TokenProvider};
use whop_sdk::{
    ApiClientBuilder, ApiError, Environment, SandboxUrls, UsersRetrieveQueryRequest, Whop,
};

const ROLE_ID: &str = "aurl_xxxxxxxxxxxxx";
const REFUSED: &str = r#"{"error":{"type":"bad_request","message":"No trust linked to this role accepts this token.","code":"oidc_exchange_no_match"}}"#;

/// An API that answers exchanges with `exchanges` in turn and any other request with a user.
struct Api {
    address: String,
    requests: Arc<Mutex<Vec<(String, String)>>>,
}

impl Api {
    async fn serve(exchanges: Vec<(&'static str, String)>) -> Self {
        let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let address = format!("http://{}", listener.local_addr().unwrap());
        let requests = Arc::new(Mutex::new(Vec::new()));
        let recorded = requests.clone();
        tokio::spawn(async move {
            let mut exchanges = exchanges.into_iter();
            loop {
                let (mut socket, _) = listener.accept().await.unwrap();
                let (head, body) = read_request(&mut socket).await;
                let (status, answer) = if head.contains("/access_tokens/exchange") {
                    exchanges.next().expect("no exchange left to answer")
                } else {
                    ("200 OK", r#"{"value":"github-id-token"}"#.to_string())
                };
                recorded.lock().unwrap().push((head, body));
                let response = format!(
                    "HTTP/1.1 {status}\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{answer}",
                    answer.len()
                );
                socket.write_all(response.as_bytes()).await.unwrap();
            }
        });
        Self { address, requests }
    }

    fn paths(&self) -> Vec<String> {
        let requests = self.requests.lock().unwrap();
        requests
            .iter()
            .map(|(head, _)| head.split(' ').nth(1).unwrap().to_string())
            .collect()
    }

    fn exchanges(&self) -> Vec<serde_json::Value> {
        let requests = self.requests.lock().unwrap();
        requests
            .iter()
            .filter(|(head, _)| head.contains("/access_tokens/exchange"))
            .map(|(_, body)| serde_json::from_str(body).unwrap())
            .collect()
    }

    fn client(&self, provider: &TokenProvider) -> Whop {
        ApiClientBuilder::new(self.address.clone())
            .token_provider(provider.clone())
            .max_retries(0)
            .build()
            .unwrap()
    }

    /// The bearer token `whop` sends a request with.
    async fn sent_token(&self, whop: &Whop) -> Result<String, OidcError> {
        if let Err(ApiError::Oidc(error)) = retrieve_user(whop).await {
            return Err(error);
        }
        let requests = self.requests.lock().unwrap();
        let (head, _) = requests
            .iter()
            .rfind(|(head, _)| head.contains("/users/"))
            .unwrap();
        let line = head
            .lines()
            .find(|line| line.to_ascii_lowercase().starts_with("authorization: "));
        Ok(line.unwrap().rsplit_once("Bearer ").unwrap().1.to_string())
    }
}

async fn read_request(socket: &mut tokio::net::TcpStream) -> (String, String) {
    let mut buffer = Vec::new();
    let mut chunk = [0u8; 4096];
    loop {
        let read = socket.read(&mut chunk).await.unwrap();
        buffer.extend_from_slice(&chunk[..read]);
        let text = String::from_utf8_lossy(&buffer).to_string();
        let Some((head, body)) = text.split_once("\r\n\r\n") else {
            continue;
        };
        let length = head
            .lines()
            .find_map(|line| {
                line.to_ascii_lowercase()
                    .strip_prefix("content-length: ")
                    .map(|value| value.parse::<usize>().unwrap())
            })
            .unwrap_or(0);
        if body.len() >= length {
            return (head.to_string(), body.to_string());
        }
    }
}

async fn retrieve_user(whop: &Whop) -> Result<(), ApiError> {
    let request = UsersRetrieveQueryRequest::default();
    let user = whop
        .users
        .retrieve("user_xxxxxxxxxxxxx", &request, None)
        .await;
    user.map(|_| ())
}

fn granted(token: &str) -> (&'static str, String) {
    let body = format!(r#"{{"access_token":"{token}","expires_in":3600}}"#);
    ("200 OK", body)
}

fn refused(status: &'static str) -> (&'static str, String) {
    (status, REFUSED.to_string())
}

fn counted_identity_token() -> IdentityToken {
    let count = AtomicUsize::new(0);
    IdentityToken::from_fn(move || {
        let token = format!("id-token-{}", count.fetch_add(1, Ordering::SeqCst) + 1);
        async move { Ok::<_, std::io::Error>(token) }
    })
}

async fn pass(time: Duration) {
    tokio::time::pause();
    tokio::time::advance(time).await;
    tokio::time::resume();
}

async fn until(condition: impl Fn() -> bool) {
    while !condition() {
        tokio::time::sleep(Duration::from_millis(1)).await;
    }
    tokio::time::sleep(Duration::from_millis(20)).await;
}

#[tokio::test]
async fn clients_exchange_at_their_own_environment_and_share_the_token_of_one() {
    let api = Api::serve(vec![granted("sandbox-token"), granted("proxy-token")]).await;
    let provider = TokenProvider::new(ROLE_ID, counted_identity_token());
    let sandbox = || {
        ApiClientBuilder::default()
            .environment(Environment::Sandbox(SandboxUrls {
                api: format!("{}/sandbox", api.address),
                vault: format!("{}/vault", api.address),
            }))
            .token_provider(provider.clone())
            .max_retries(0)
    };

    let mut tokens = Vec::new();
    for builder in [sandbox(), sandbox()] {
        tokens.push(api.sent_token(&builder.build().unwrap()).await.unwrap());
    }
    let proxy = ApiClientBuilder::new(format!("{}/proxy/", api.address))
        .token_provider(provider.clone())
        .max_retries(0)
        .build()
        .unwrap();
    tokens.push(api.sent_token(&proxy).await.unwrap());

    assert_eq!(tokens, ["sandbox-token", "sandbox-token", "proxy-token"]);
    assert_eq!(
        api.paths(),
        [
            "/sandbox/access_tokens/exchange",
            "/sandbox/users/user_xxxxxxxxxxxxx",
            "/sandbox/users/user_xxxxxxxxxxxxx",
            "/proxy/access_tokens/exchange",
            "/proxy/users/user_xxxxxxxxxxxxx",
        ]
    );
    assert_eq!(
        api.exchanges()[0],
        serde_json::json!({
            "grant_type": "urn:ietf:params:oauth:grant-type:token-exchange",
            "subject_token_type": "urn:ietf:params:oauth:token-type:id_token",
            "subject_token": "id-token-1",
            "role_id": ROLE_ID,
        })
    );
}

#[tokio::test]
async fn renews_in_the_background_with_a_fresh_identity_token_while_requests_keep_the_current_one()
{
    let api = Api::serve(vec![granted("whop-token-1"), granted("whop-token-2")]).await;
    let whop = api.client(&TokenProvider::new(ROLE_ID, counted_identity_token()));

    assert_eq!(api.sent_token(&whop).await.unwrap(), "whop-token-1");
    pass(Duration::from_secs(3600 - 601)).await;
    assert_eq!(api.sent_token(&whop).await.unwrap(), "whop-token-1");
    assert_eq!(api.exchanges().len(), 1);

    pass(Duration::from_secs(601 - 119)).await;
    assert_eq!(api.sent_token(&whop).await.unwrap(), "whop-token-1");
    until(|| api.exchanges().len() == 2).await;
    assert_eq!(api.sent_token(&whop).await.unwrap(), "whop-token-2");
    assert_eq!(api.exchanges()[1]["subject_token"], "id-token-2");
}

#[tokio::test]
async fn concurrent_requests_with_no_token_share_one_exchange_and_its_error() {
    let api = Api::serve(vec![refused("400 Bad Request")]).await;
    let whop = api.client(&TokenProvider::new(ROLE_ID, counted_identity_token()));

    let errors = futures::future::join_all((0..5).map(|_| api.sent_token(&whop))).await;

    let first = errors[0].clone().unwrap_err();
    assert_eq!(first.status, Some(400));
    assert_eq!(first.code.as_deref(), Some("oidc_exchange_no_match"));
    assert_eq!(
        first.to_string(),
        "No trust linked to this role accepts this token."
    );
    for error in errors {
        assert_eq!(error.unwrap_err().retry_at, first.retry_at);
    }
    assert_eq!(api.paths(), ["/access_tokens/exchange"]);
}

#[tokio::test]
async fn a_failed_exchange_is_not_repeated_until_its_retry_time() {
    let api = Api::serve(vec![
        refused("400 Bad Request"),
        refused("429 Too Many Requests\r\nRetry-After: 7"),
        granted("whop-token-1"),
    ])
    .await;
    let whop = api.client(&TokenProvider::new(ROLE_ID, counted_identity_token()));
    let retry_in = |error: OidcError| {
        let wait = error.retry_at.unwrap() - Utc::now();
        wait.as_seconds_f64()
    };

    let error = api.sent_token(&whop).await.unwrap_err();
    assert!((1.5..=2.2).contains(&retry_in(error)));
    pass(Duration::from_millis(1500)).await;
    api.sent_token(&whop).await.unwrap_err();
    assert_eq!(api.exchanges().len(), 1);

    pass(Duration::from_millis(800)).await;
    let error = api.sent_token(&whop).await.unwrap_err();
    assert!((6.5..=7.0).contains(&retry_in(error)));
    pass(Duration::from_secs(8)).await;
    assert_eq!(api.sent_token(&whop).await.unwrap(), "whop-token-1");
    assert_eq!(api.exchanges().len(), 3);
}

#[tokio::test]
async fn a_failed_renewal_keeps_the_current_token_until_thirty_seconds_before_it_expires() {
    let api = Api::serve(vec![
        granted("whop-token-1"),
        refused("503 Service Unavailable\r\nRetry-After: 60"),
    ])
    .await;
    let whop = api.client(&TokenProvider::new(ROLE_ID, counted_identity_token()));

    assert_eq!(api.sent_token(&whop).await.unwrap(), "whop-token-1");
    pass(Duration::from_secs(3600 - 60)).await;
    assert_eq!(api.sent_token(&whop).await.unwrap(), "whop-token-1");
    until(|| api.exchanges().len() == 2).await;
    assert_eq!(api.sent_token(&whop).await.unwrap(), "whop-token-1");

    pass(Duration::from_secs(30)).await;
    assert_eq!(api.sent_token(&whop).await.unwrap_err().status, Some(503));
}

#[tokio::test]
async fn a_hung_identity_token_source_fails_the_renewal_at_its_deadline() {
    let api = Api::serve(vec![]).await;
    let asked = Arc::new(Semaphore::new(0));
    let asking = asked.clone();
    let whop = api.client(&TokenProvider::new(
        ROLE_ID,
        IdentityToken::from_fn(move || {
            asking.add_permits(1);
            std::future::pending::<Result<String, std::io::Error>>()
        }),
    ));

    let expire = async {
        let _asked = asked.acquire().await.unwrap();
        pass(Duration::from_secs(30)).await;
    };
    let (error, ()) = tokio::join!(api.sent_token(&whop), expire);

    assert_eq!(
        error.unwrap_err().to_string(),
        "The token renewal timed out after 30 seconds."
    );
}

#[tokio::test]
async fn a_renewal_its_runtime_stopped_running_is_started_again() {
    let api = Api::serve(vec![granted("whop-token-1"), granted("whop-token-2")]).await;
    let asked = Arc::new(AtomicUsize::new(0));
    let counted = asked.clone();
    let hung_once = IdentityToken::from_fn(move || {
        let hangs = counted.fetch_add(1, Ordering::SeqCst) == 1;
        async move {
            if hangs {
                std::future::pending::<()>().await;
            }
            Ok::<_, std::io::Error>("id-token".to_string())
        }
    });
    let whop = api.client(&TokenProvider::new(ROLE_ID, hung_once));

    api.sent_token(&whop).await.unwrap();
    pass(Duration::from_secs(3600 - 119)).await;
    api.sent_token(&whop).await.unwrap();
    until(|| asked.load(Ordering::SeqCst) == 2).await;
    // Unlike `pass`, moves the clock without letting the renewal see it, as between two `block_on`
    // calls on a current-thread runtime.
    tokio::time::pause();
    let _ = tokio::time::advance(Duration::from_secs(119)).now_or_never();
    tokio::time::resume();

    assert_eq!(api.sent_token(&whop).await.unwrap(), "whop-token-2");
}

/// What a request gets just after a renewal that began 31 seconds before expiry and failed `elapsed`
/// later.
async fn after_a_renewal_that_failed(elapsed: Duration) -> Result<String, OidcError> {
    let api = Api::serve(vec![granted("whop-token-1"), granted("whop-token-2")]).await;
    let asked = Arc::new(AtomicUsize::new(0));
    let fail = Arc::new(Semaphore::new(0));
    let (counted, failing) = (asked.clone(), fail.clone());
    let fails_once_told = IdentityToken::from_fn(move || {
        let fails = counted.fetch_add(1, Ordering::SeqCst) == 1;
        let failing = failing.clone();
        async move {
            if fails {
                let _told = failing.acquire().await.unwrap();
                return Err(std::io::Error::other("connection reset"));
            }
            Ok("id-token".to_string())
        }
    });
    let whop = api.client(&TokenProvider::new(ROLE_ID, fails_once_told));

    assert_eq!(api.sent_token(&whop).await.unwrap(), "whop-token-1");
    pass(Duration::from_secs(3600 - 31)).await;
    assert_eq!(api.sent_token(&whop).await.unwrap(), "whop-token-1");
    until(|| asked.load(Ordering::SeqCst) == 2).await;
    fail.add_permits(1);
    pass(elapsed).await;
    tokio::time::sleep(Duration::from_millis(20)).await;
    api.sent_token(&whop).await
}

#[tokio::test]
async fn a_renewal_the_process_was_frozen_in_fails_no_request() {
    let sent = after_a_renewal_that_failed(Duration::from_secs(3 * 3600)).await;

    assert_eq!(sent.unwrap(), "whop-token-2");
}

#[tokio::test]
async fn a_renewal_that_fails_as_the_token_stops_being_usable_fails_requests() {
    let sent = after_a_renewal_that_failed(Duration::from_secs(2)).await;

    assert_eq!(sent.unwrap_err().to_string(), "connection reset");
}

#[test]
fn a_renewal_lost_with_its_runtime_is_started_again() {
    let asked = Arc::new(AtomicUsize::new(0));
    let counted = asked.clone();
    let provider = TokenProvider::new(
        ROLE_ID,
        IdentityToken::from_fn(move || {
            let hangs = counted.fetch_add(1, Ordering::SeqCst) == 0;
            async move {
                if hangs {
                    std::future::pending::<()>().await;
                }
                Ok::<_, std::io::Error>("id-token".to_string())
            }
        }),
    );
    let retrieve = || {
        let runtime = tokio::runtime::Builder::new_current_thread()
            .enable_all()
            .build()
            .unwrap();
        runtime.block_on(async {
            let whop = ApiClientBuilder::new("http://127.0.0.1:9")
                .token_provider(provider.clone())
                .max_retries(0)
                .build()
                .unwrap();
            tokio::time::timeout(Duration::from_millis(500), retrieve_user(&whop)).await
        })
    };

    assert!(retrieve().is_err());
    let refused = retrieve().expect("no second renewal was started");

    assert!(matches!(refused, Err(ApiError::Oidc(_))), "{refused:?}");
    assert_eq!(asked.load(Ordering::SeqCst), 2);
}

#[tokio::test]
async fn a_panic_in_the_identity_token_source_is_a_failed_exchange() {
    let api = Api::serve(vec![]).await;
    let asked = Arc::new(AtomicUsize::new(0));
    let counted = asked.clone();
    let whop = api.client(&TokenProvider::new(
        ROLE_ID,
        IdentityToken::from_fn(move || {
            counted.fetch_add(1, Ordering::SeqCst);
            async { panic!("no identity token") as Result<String, std::io::Error> }
        }),
    ));

    for _ in 0..2 {
        let error = api.sent_token(&whop).await.unwrap_err();
        assert!(error.retry_at.is_some());
    }

    assert_eq!(asked.load(Ordering::SeqCst), 1);
}

#[tokio::test]
async fn an_identity_token_failure_is_the_source_of_the_error_and_a_missing_role_is_named() {
    let api = Api::serve(vec![]).await;
    let source = IdentityToken::from_fn(|| async { std::env::var("WHOP_ID_TOKEN_NOT_SET") });

    let error = api
        .sent_token(&api.client(&TokenProvider::new(ROLE_ID, source.clone())))
        .await
        .unwrap_err();
    let missing_role = api
        .sent_token(&api.client(&TokenProvider::new("", source)))
        .await
        .unwrap_err();

    assert!(std::error::Error::source(&error)
        .unwrap()
        .is::<std::env::VarError>());
    assert!(error.retry_at.is_some());
    assert!(missing_role.to_string().contains("role_id"));
}

#[tokio::test]
async fn github_actions_requests_the_default_or_given_audience_and_explains_a_missing_permission() {
    std::env::remove_var("ACTIONS_ID_TOKEN_REQUEST_URL");
    std::env::remove_var("ACTIONS_ID_TOKEN_REQUEST_TOKEN");
    let api = Api::serve(vec![granted("whop-token-1"), granted("whop-token-2")]).await;
    let client = |identity| api.client(&TokenProvider::new(ROLE_ID, identity));

    let missing = api
        .sent_token(&client(IdentityToken::github_actions()))
        .await
        .unwrap_err();
    assert!(missing.to_string().contains("id-token: write"));

    std::env::set_var(
        "ACTIONS_ID_TOKEN_REQUEST_URL",
        format!("{}/idtoken?api-version=2.0", api.address),
    );
    std::env::set_var("ACTIONS_ID_TOKEN_REQUEST_TOKEN", "request-token");
    let custom = IdentityToken::github_actions_with_audience("https://example.com");
    for identity in [IdentityToken::github_actions(), custom] {
        api.sent_token(&client(identity)).await.unwrap();
    }

    let requests = api.requests.lock().unwrap().clone();
    assert!(requests[0]
        .0
        .to_ascii_lowercase()
        .contains("authorization: bearer request-token"));
    assert!(requests[1].1.contains(r#""github-id-token""#));
    let asked: Vec<_> = requests
        .iter()
        .filter_map(|(head, _)| head.split(' ').nth(1))
        .filter(|path| path.starts_with("/idtoken"))
        .collect();
    assert_eq!(
        asked,
        [
            "/idtoken?api-version=2.0&audience=https%3A%2F%2Fapi.whop.com",
            "/idtoken?api-version=2.0&audience=https%3A%2F%2Fexample.com",
        ]
    );
}

#[test]
fn debug_output_names_the_role_and_source_and_no_token() {
    let provider = TokenProvider::new(ROLE_ID, IdentityToken::github_actions());

    assert_eq!(
        format!("{provider:?}"),
        r#"TokenProvider { role_id: "aurl_xxxxxxxxxxxxx", identity_token: GitHubActions { audience: "https://api.whop.com" }, .. }"#
    );
}
