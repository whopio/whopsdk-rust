//! Authenticate with your cloud provider's OIDC identity token instead of an API key.
//!
//! A client built with a [`TokenProvider`] exchanges an identity token for a short-lived Whop access
//! token that assumes a role, and renews it before it expires:
//!
//! ```no_run
//! # async fn run() -> Result<(), Box<dyn std::error::Error>> {
//! use whop_sdk::oidc::{IdentityToken, TokenProvider};
//! use whop_sdk::ApiClientBuilder;
//!
//! let whop = ApiClientBuilder::default()
//!     .token_provider(TokenProvider::new("aurl_xxxxxxxxxxxxx", IdentityToken::github_actions()))
//!     .build()?;
//! # Ok(())
//! # }
//! ```
//!
//! The exchange goes to the API the client itself uses, its `environment` or base URL. Clients of the
//! same API that share a provider share its access token.
//!
//! The client asks the provider for the token before each request. The provider reuses one until a
//! random point two to ten minutes before it expires, so processes started together don't renew
//! together, and then exchanges a fresh identity token in the background. Requests keep the current
//! token while it has more than 30 seconds left, so only a request without one waits for the exchange,
//! and requests that wait share its outcome. A renewal, identity token included, fails after 30
//! seconds. A failed renewal is tried again after a backoff; once no valid token remains, requests
//! fail with [`ApiError::Oidc`](crate::ApiError::Oidc) without exchanging until the error's
//! [`retry_at`](OidcError::retry_at).
//!
//! [`IdentityToken::github_actions`] and [`IdentityToken::google_cloud`] request
//! [`DEFAULT_AUDIENCE`]. For a trust with another audience, use
//! [`IdentityToken::github_actions_with_audience`] or
//! [`IdentityToken::google_cloud_with_audience`]. For any other provider, use
//! [`IdentityToken::from_fn`].

use std::collections::HashMap;
use std::error::Error;
use std::fmt;
use std::future::Future;
use std::panic::AssertUnwindSafe;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::time::Duration;

use chrono::{DateTime, TimeDelta, Utc};
use futures::future::{BoxFuture, FutureExt, Shared};
use reqwest::header::HeaderMap;
use serde::Deserialize;
use tokio::task::AbortHandle;
use tokio::time::Instant;

use crate::live::jitter;

/// The audience [`IdentityToken::github_actions`] and [`IdentityToken::google_cloud`] request, and
/// the one to set on your trust.
pub const DEFAULT_AUDIENCE: &str = "https://api.whop.com";

const GRANT_TYPE: &str = "urn:ietf:params:oauth:grant-type:token-exchange";
const ID_TOKEN_TYPE: &str = "urn:ietf:params:oauth:token-type:id_token";
const HTTP_TIMEOUT: Duration = Duration::from_secs(10);
const RENEWAL_TIMEOUT: Duration = Duration::from_secs(30);
const RENEW_BEFORE_EXPIRY_MIN: Duration = Duration::from_secs(2 * 60);
const RENEW_BEFORE_EXPIRY_MAX: Duration = Duration::from_secs(10 * 60);
const UNUSABLE_BEFORE_EXPIRY: Duration = Duration::from_secs(30);
const FIRST_BACKOFF: Duration = Duration::from_secs(2);
const MAX_BACKOFF: Duration = Duration::from_secs(60);
const GOOGLE_METADATA_IDENTITY_URL: &str =
    "http://metadata.google.internal/computeMetadata/v1/instance/service-accounts/default/identity";

type BoxError = Box<dyn Error + Send + Sync>;

/// Where identity tokens come from. It is asked again for every exchange.
#[derive(Clone)]
pub struct IdentityToken(Source);

#[derive(Clone)]
enum Source {
    GitHubActions { audience: String },
    GoogleCloud { audience: String },
    Custom(Arc<dyn Fn() -> BoxFuture<'static, Result<String, BoxError>> + Send + Sync>),
}

impl IdentityToken {
    /// The job's token from GitHub Actions, for [`DEFAULT_AUDIENCE`]. The job needs
    /// `permissions: id-token: write`.
    pub fn github_actions() -> Self {
        Self::github_actions_with_audience(DEFAULT_AUDIENCE)
    }

    /// The job's token from GitHub Actions, for `audience`. It must equal the audience on your
    /// trust.
    pub fn github_actions_with_audience(audience: impl Into<String>) -> Self {
        Self(Source::GitHubActions {
            audience: audience.into(),
        })
    }

    /// The token of the service account the workload runs as, for [`DEFAULT_AUDIENCE`], from the
    /// Google Cloud metadata server, on Cloud Run, Cloud Functions, Compute Engine, or GKE with
    /// Workload Identity.
    pub fn google_cloud() -> Self {
        Self::google_cloud_with_audience(DEFAULT_AUDIENCE)
    }

    /// The service account's token from the Google Cloud metadata server, for `audience`. It must
    /// equal the audience on your trust.
    pub fn google_cloud_with_audience(audience: impl Into<String>) -> Self {
        Self(Source::GoogleCloud {
            audience: audience.into(),
        })
    }

    /// The token `source` returns. It is called for every exchange, so return a fresh token rather
    /// than a stored one. Its time counts toward the renewal's 30 seconds, after which its future is
    /// dropped.
    ///
    /// ```
    /// use whop_sdk::oidc::IdentityToken;
    ///
    /// let gitlab = IdentityToken::from_fn(|| async { std::env::var("WHOP_ID_TOKEN") });
    /// ```
    pub fn from_fn<F, Fut, E>(source: F) -> Self
    where
        F: Fn() -> Fut + Send + Sync + 'static,
        Fut: Future<Output = Result<String, E>> + Send + 'static,
        E: Into<BoxError>,
    {
        Self(Source::Custom(Arc::new(move || {
            let token = source();
            async move { token.await.map_err(Into::into) }.boxed()
        })))
    }

    async fn resolve(&self, http: &reqwest::Client) -> Result<String, OidcError> {
        match &self.0 {
            Source::GitHubActions { audience } => github_actions_token(http, audience).await,
            Source::GoogleCloud { audience } => {
                google_cloud_token(http, GOOGLE_METADATA_IDENTITY_URL, audience).await
            }
            Source::Custom(source) => source().await.map_err(OidcError::caused_by),
        }
    }
}

impl fmt::Debug for IdentityToken {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match &self.0 {
            Source::GitHubActions { audience } => f
                .debug_struct("GitHubActions")
                .field("audience", audience)
                .finish(),
            Source::GoogleCloud { audience } => f
                .debug_struct("GoogleCloud")
                .field("audience", audience)
                .finish(),
            Source::Custom(_) => f.write_str("Custom"),
        }
    }
}

/// A failed exchange or identity token request. Any other error behind it, such as a network error
/// or one from [`IdentityToken::from_fn`], is its [`source`](Error::source).
#[derive(Debug, Clone)]
#[non_exhaustive]
pub struct OidcError {
    pub message: String,
    /// The status the API or the provider refused the request with.
    pub status: Option<u16>,
    /// The API's error code, when it sent one.
    pub code: Option<String>,
    /// When the provider exchanges again: the API's `Retry-After` or `RateLimit-Reset`, up to a
    /// minute, or otherwise 2 seconds, doubling with each failure in a row up to a minute, give or
    /// take 10%. Every error a request fails with has it.
    pub retry_at: Option<DateTime<Utc>>,
    source: Option<Arc<dyn Error + Send + Sync>>,
}

impl OidcError {
    fn new(message: impl Into<String>) -> Self {
        Self {
            message: message.into(),
            status: None,
            code: None,
            retry_at: None,
            source: None,
        }
    }

    fn refused(status: reqwest::StatusCode, message: impl Into<String>) -> Self {
        Self {
            status: Some(status.as_u16()),
            ..Self::new(message)
        }
    }

    fn caused_by(error: impl Into<BoxError>) -> Self {
        let error = error.into();
        Self {
            message: error.to_string(),
            source: Some(error.into()),
            ..Self::new("")
        }
    }
}

impl fmt::Display for OidcError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.message)
    }
}

impl Error for OidcError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        self.source.as_deref().map(|source| source as _)
    }
}

/// Access tokens for a client, exchanged from an identity token and renewed before they expire. Pass
/// it to `ApiClientBuilder::token_provider`, or as a `ClientConfig`'s `token_provider`.
#[derive(Clone)]
pub struct TokenProvider(Arc<Provider>);

struct Provider {
    role_id: String,
    identity_token: IdentityToken,
    tokens: Mutex<HashMap<String, Arc<RenewingToken>>>,
}

impl TokenProvider {
    /// A provider of access tokens that assume `role_id`, prefixed `aurl_`. A trust linked to the
    /// role must accept the identity token.
    pub fn new(role_id: impl Into<String>, identity_token: IdentityToken) -> Self {
        Self(Arc::new(Provider {
            role_id: role_id.into(),
            identity_token,
            tokens: Mutex::default(),
        }))
    }

    /// The access token for a client of the API at `base_url`.
    pub(crate) async fn access_token(&self, base_url: &str) -> Result<String, OidcError> {
        let url = format!("{}/access_tokens/exchange", base_url.trim_end_matches('/'));
        let token = lock(&self.0.tokens)
            .entry(url)
            .or_insert_with_key(|url| {
                Arc::new(RenewingToken {
                    role_id: self.0.role_id.clone(),
                    identity_token: self.0.identity_token.clone(),
                    url: url.clone(),
                    state: Mutex::default(),
                })
            })
            .clone();
        token.get().await
    }
}

impl fmt::Debug for TokenProvider {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("TokenProvider")
            .field("role_id", &self.0.role_id)
            .field("identity_token", &self.0.identity_token)
            .finish_non_exhaustive()
    }
}

struct RenewingToken {
    role_id: String,
    identity_token: IdentityToken,
    url: String,
    state: Mutex<State>,
}

#[derive(Default)]
struct State {
    current: Option<AccessToken>,
    failure: Option<Failure>,
    renewal: Option<Renewal>,
}

struct AccessToken {
    value: String,
    renew_at: Instant,
    usable_until: Instant,
}

struct Failure {
    error: OidcError,
    retry_at: Instant,
    backoff: Duration,
}

struct Renewal {
    started: Instant,
    task: AbortHandle,
    /// `None` when the task never finished, because its runtime shut down or a later one took over, or
    /// when it began with a usable token and ended with an expired one. The deadline is too short for
    /// that unless the process was frozen meanwhile, so its error or token is out of date, and callers
    /// exchange again.
    outcome: Shared<BoxFuture<'static, Option<Result<String, OidcError>>>>,
}

impl State {
    fn usable_token(&self, at: Instant) -> Option<&AccessToken> {
        self.current
            .as_ref()
            .filter(|token| at < token.usable_until)
    }
}

impl Renewal {
    // Its runtime can also stop running it without ending it: a current-thread runtime does between
    // calls to `block_on`. Its timers have run out by the time it goes on, so it can only fail.
    fn lost(&self, now: Instant) -> bool {
        self.task.is_finished() || now >= self.started + RENEWAL_TIMEOUT
    }
}

impl RenewingToken {
    async fn get(self: &Arc<Self>) -> Result<String, OidcError> {
        let mut attempts = 0;
        loop {
            let renewal = {
                let mut state = lock(&self.state);
                let now = Instant::now();
                if let Some(token) = state.current.as_ref().filter(|token| now < token.renew_at) {
                    return Ok(token.value.clone());
                }
                let usable = state.usable_token(now).map(|token| token.value.clone());
                if let Some(failure) = state.failure.as_ref().filter(|last| now < last.retry_at) {
                    return usable.ok_or_else(|| failure.error.clone());
                }
                if state.renewal.as_ref().is_none_or(|last| last.lost(now)) {
                    if let Some(lost) = state.renewal.replace(self.start_renewal(now)) {
                        lost.task.abort();
                    }
                }
                if let Some(token) = usable {
                    return Ok(token);
                }
                state
                    .renewal
                    .as_ref()
                    .map(|renewal| renewal.outcome.clone())
            };
            let outcome = match renewal {
                Some(renewal) => renewal.await,
                None => None,
            };
            attempts += 1;
            match outcome {
                Some(outcome) => return outcome,
                None if attempts < 2 => {}
                None => {
                    return Err(OidcError {
                        retry_at: Some(Utc::now()),
                        ..OidcError::new("The token renewal was cancelled.")
                    })
                }
            }
        }
    }

    fn start_renewal(self: &Arc<Self>, started: Instant) -> Renewal {
        let token = self.clone();
        let task = tokio::spawn(async move { token.renew(started).await });
        Renewal {
            started,
            task: task.abort_handle(),
            outcome: task.map(|ended| ended.ok().flatten()).boxed().shared(),
        }
    }

    async fn renew(&self, started: Instant) -> Option<Result<String, OidcError>> {
        let exchange = AssertUnwindSafe(self.exchange()).catch_unwind();
        let outcome = match tokio::time::timeout(RENEWAL_TIMEOUT, exchange).await {
            Ok(Ok(outcome)) => outcome,
            Ok(Err(_)) => Err(OidcError::new("The identity token source panicked.")),
            Err(_) => Err(OidcError::new(format!(
                "The token renewal timed out after {} seconds.",
                RENEWAL_TIMEOUT.as_secs()
            ))),
        };
        let mut state = lock(&self.state);
        state
            .renewal
            .take_if(|renewal| renewal.started == started)?;
        let began_usable = state.usable_token(started).is_some();
        let outcome = outcome.map(|token| {
            state.failure = None;
            state.current.insert(token).value.clone()
        });
        let expired =
            |token: &AccessToken| Instant::now() >= token.usable_until + UNUSABLE_BEFORE_EXPIRY;
        if began_usable && state.current.as_ref().is_some_and(expired) {
            return None;
        }
        Some(outcome.map_err(|error| {
            let failure = Failure::after(state.failure.take(), error);
            state.failure.insert(failure).error.clone()
        }))
    }

    async fn exchange(&self) -> Result<AccessToken, OidcError> {
        if self.role_id.is_empty() {
            return Err(OidcError::new("Pass the role to assume as role_id."));
        }

        let http = reqwest::Client::builder()
            .timeout(HTTP_TIMEOUT)
            .build()
            .map_err(OidcError::caused_by)?;
        let subject_token = self.identity_token.resolve(&http).await?;
        let sent_at = Instant::now();
        let response = http
            .post(&self.url)
            .json(&serde_json::json!({
                "grant_type": GRANT_TYPE,
                "subject_token_type": ID_TOKEN_TYPE,
                "subject_token": subject_token,
                "role_id": self.role_id,
            }))
            .send()
            .await
            .map_err(OidcError::caused_by)?;
        let status = response.status();
        let retry_at = retry_hint(response.headers());
        let body = response.bytes().await.map_err(OidcError::caused_by)?;
        let payload: ExchangeResponse = serde_json::from_slice(&body).unwrap_or_default();

        if !status.is_success() {
            let error = payload.error.unwrap_or_default();
            let message = error
                .message
                .unwrap_or_else(|| format!("The token exchange failed with {}.", status.as_u16()));
            return Err(OidcError {
                code: error.code,
                retry_at,
                ..OidcError::refused(status, message)
            });
        }
        match (payload.access_token, payload.expires_in) {
            (Some(value), Some(seconds)) => Ok(AccessToken::new(
                value,
                sent_at,
                Duration::from_secs(seconds),
            )),
            _ => Err(OidcError::refused(
                status,
                "The token exchange returned no access token.",
            )),
        }
    }
}

impl AccessToken {
    fn new(value: String, sent_at: Instant, lifetime: Duration) -> Self {
        let spread = RENEW_BEFORE_EXPIRY_MAX - RENEW_BEFORE_EXPIRY_MIN;
        let renew_before = (RENEW_BEFORE_EXPIRY_MIN + spread.mul_f64(jitter())).min(lifetime / 2);
        Self {
            value,
            renew_at: sent_at + (lifetime - renew_before),
            usable_until: sent_at + lifetime.saturating_sub(UNUSABLE_BEFORE_EXPIRY),
        }
    }
}

impl Failure {
    fn after(previous: Option<Self>, error: OidcError) -> Self {
        let backoff = previous.map_or(FIRST_BACKOFF, |last| (last.backoff * 2).min(MAX_BACKOFF));
        let wait = error
            .retry_at
            .and_then(|retry_at| (retry_at - Utc::now()).to_std().ok())
            .unwrap_or_else(|| backoff.mul_f64(0.9 + 0.2 * jitter()));
        Self {
            error: OidcError {
                retry_at: Some(Utc::now() + wait),
                ..error
            },
            retry_at: Instant::now() + wait,
            backoff,
        }
    }
}

fn retry_hint(headers: &HeaderMap) -> Option<DateTime<Utc>> {
    let now = Utc::now();
    let header = |name| headers.get(name)?.to_str().ok().map(str::trim);
    let after = header("Retry-After").and_then(|value| match value.parse() {
        Ok(seconds) => TimeDelta::try_seconds(seconds),
        Err(_) => Some(DateTime::parse_from_rfc2822(value).ok()?.to_utc() - now),
    });
    let reset = header("RateLimit-Reset")
        .and_then(|value| DateTime::from_timestamp(value.parse().ok()?, 0))
        .map(|reset| reset - now);
    let wait = [after, reset]
        .into_iter()
        .flatten()
        .find(|wait| *wait > TimeDelta::zero())?;
    Some(now + wait.to_std().ok()?.min(MAX_BACKOFF))
}

fn lock<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    mutex.lock().unwrap_or_else(PoisonError::into_inner)
}

#[derive(Debug, Default, Deserialize)]
struct ExchangeResponse {
    access_token: Option<String>,
    expires_in: Option<u64>,
    error: Option<ExchangeError>,
}

#[derive(Debug, Default, Deserialize)]
struct ExchangeError {
    message: Option<String>,
    code: Option<String>,
}

async fn github_actions_token(http: &reqwest::Client, audience: &str) -> Result<String, OidcError> {
    let request_url = std::env::var("ACTIONS_ID_TOKEN_REQUEST_URL").unwrap_or_default();
    let request_token = std::env::var("ACTIONS_ID_TOKEN_REQUEST_TOKEN").unwrap_or_default();
    if request_url.is_empty() || request_token.is_empty() {
        return Err(OidcError::new(
            "GitHub Actions did not provide an identity token. Give the job permissions: id-token: write.",
        ));
    }

    let response = http
        .get(request_url)
        .query(&[("audience", audience)])
        .bearer_auth(request_token)
        .send()
        .await
        .map_err(OidcError::caused_by)?;
    let status = response.status();
    if !status.is_success() {
        return Err(OidcError::refused(
            status,
            format!(
                "GitHub Actions refused the identity token request with {}.",
                status.as_u16()
            ),
        ));
    }

    #[derive(Deserialize)]
    struct GitHubToken {
        value: Option<String>,
    }
    let token: GitHubToken =
        serde_json::from_slice(&response.bytes().await.map_err(OidcError::caused_by)?)
            .unwrap_or(GitHubToken { value: None });
    token
        .value
        .ok_or_else(|| OidcError::refused(status, "GitHub Actions returned no identity token."))
}

async fn google_cloud_token(
    http: &reqwest::Client,
    metadata_url: &str,
    audience: &str,
) -> Result<String, OidcError> {
    let response = http
        .get(metadata_url)
        .query(&[("audience", audience)])
        .header("Metadata-Flavor", "Google")
        .send()
        .await
        .map_err(OidcError::caused_by)?;
    let status = response.status();
    if !status.is_success() {
        return Err(OidcError::refused(
            status,
            format!(
                "The Google Cloud metadata server refused the identity token request with {}.",
                status.as_u16()
            ),
        ));
    }
    let token = response.text().await.map_err(OidcError::caused_by)?;
    Ok(token.trim().to_string())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::{Arc, Mutex};
    use tokio::io::{AsyncReadExt, AsyncWriteExt};
    use tokio::net::TcpListener;

    #[test]
    fn waits_as_long_as_the_api_asks_up_to_a_minute() {
        let date = (Utc::now() + TimeDelta::seconds(20)).to_rfc2822();
        let reset = (Utc::now().timestamp() + 30).to_string();
        for (name, value, expected) in [
            ("Retry-After", "7", Some(7)),
            ("Retry-After", "3600", Some(60)),
            ("Retry-After", date.as_str(), Some(20)),
            ("RateLimit-Reset", reset.as_str(), Some(30)),
            ("Retry-After", "0", None),
            ("Retry-After", "soon", None),
        ] {
            let headers = HeaderMap::from_iter([(
                name.to_lowercase().parse().unwrap(),
                value.parse().unwrap(),
            )]);

            let wait = retry_hint(&headers).map(|retry_at| retry_at - Utc::now());

            let near = |wait: TimeDelta, seconds: i64| {
                (wait - TimeDelta::seconds(seconds)).abs() < TimeDelta::milliseconds(1100)
            };
            match (wait, expected) {
                (Some(wait), Some(seconds)) => assert!(near(wait, seconds), "{name}: {value}"),
                (wait, expected) => assert_eq!(wait.is_some(), expected.is_some(), "{value}"),
            }
        }
    }

    #[test]
    fn doubles_the_backoff_with_each_failure_in_a_row_up_to_a_minute() {
        let mut failure = None;
        for seconds in [2, 4, 8, 16, 32, 60, 60] {
            let next = Failure::after(failure.take(), OidcError::new("refused"));

            assert_eq!(next.backoff, Duration::from_secs(seconds));
            failure = Some(next);
        }
    }

    #[test]
    fn renews_a_short_lived_token_no_earlier_than_halfway_through_its_life() {
        let token = AccessToken::new(
            "whop-token".to_string(),
            Instant::now(),
            Duration::from_secs(100),
        );

        let left = token.renew_at - Instant::now();
        assert!((49.0..=50.0).contains(&left.as_secs_f64()), "{left:?}");
    }

    #[derive(Debug, Clone)]
    struct Recorded {
        request_line: String,
        headers: Vec<(String, String)>,
    }

    impl Recorded {
        fn header(&self, name: &str) -> Option<&str> {
            self.headers
                .iter()
                .find(|(key, _)| key.eq_ignore_ascii_case(name))
                .map(|(_, value)| value.as_str())
        }
    }

    async fn serve(responses: Vec<&'static str>) -> (String, Arc<Mutex<Vec<Recorded>>>) {
        let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let address = format!("http://{}", listener.local_addr().unwrap());
        let recorded = Arc::new(Mutex::new(Vec::new()));
        let sink = recorded.clone();
        tokio::spawn(async move {
            for body in responses {
                let (mut socket, _) = listener.accept().await.unwrap();
                let mut buffer = Vec::new();
                let mut chunk = [0u8; 4096];
                let header_end = loop {
                    let read = socket.read(&mut chunk).await.unwrap();
                    buffer.extend_from_slice(&chunk[..read]);
                    if let Some(position) =
                        buffer.windows(4).position(|window| window == b"\r\n\r\n")
                    {
                        break position + 4;
                    }
                };
                let head = String::from_utf8_lossy(&buffer[..header_end]).to_string();
                let mut lines = head.lines();
                let request_line = lines.next().unwrap_or_default().to_string();
                let headers: Vec<(String, String)> = lines
                    .filter_map(|line| {
                        line.split_once(": ")
                            .map(|(key, value)| (key.to_string(), value.to_string()))
                    })
                    .collect();
                sink.lock().unwrap().push(Recorded {
                    request_line,
                    headers,
                });
                let response = format!(
                    "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
                    body.len()
                );
                socket.write_all(response.as_bytes()).await.unwrap();
            }
        });
        (address, recorded)
    }

    #[tokio::test]
    async fn asks_the_google_cloud_metadata_server_for_the_audience() {
        let (address, recorded) = serve(vec!["google-id-token\n"]).await;

        let token = google_cloud_token(
            &reqwest::Client::new(),
            &format!("{address}/identity"),
            "https://example.com",
        )
        .await
        .unwrap();

        assert_eq!(token, "google-id-token");
        let request = recorded.lock().unwrap()[0].clone();
        assert_eq!(
            request.request_line,
            "GET /identity?audience=https%3A%2F%2Fexample.com HTTP/1.1"
        );
        assert_eq!(request.header("Metadata-Flavor"), Some("Google"));
    }

    #[tokio::test]
    async fn google_cloud_asks_the_metadata_server_for_the_default_or_given_audience() {
        let (proxy, recorded) = serve(vec!["default-id-token", "custom-id-token"]).await;
        let http = reqwest::Client::builder()
            .proxy(reqwest::Proxy::http(proxy).unwrap())
            .build()
            .unwrap();

        let default_token = IdentityToken::google_cloud().resolve(&http).await.unwrap();
        let custom_token = IdentityToken::google_cloud_with_audience("https://example.com")
            .resolve(&http)
            .await
            .unwrap();

        assert_eq!(default_token, "default-id-token");
        assert_eq!(custom_token, "custom-id-token");
        let requests = recorded.lock().unwrap().clone();
        assert_eq!(
            requests[0].request_line,
            format!(
                "GET {GOOGLE_METADATA_IDENTITY_URL}?audience=https%3A%2F%2Fapi.whop.com HTTP/1.1"
            )
        );
        assert_eq!(
            requests[1].request_line,
            format!(
                "GET {GOOGLE_METADATA_IDENTITY_URL}?audience=https%3A%2F%2Fexample.com HTTP/1.1"
            )
        );
    }
}
