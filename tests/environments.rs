//! Where a request goes. Fern's Rust generator before 0.49.0 sent every request to the production
//! environment, ahead of a `base_url` you set, once the environments carried more than one URL, and
//! embedded no sandbox URLs: a client built for sandbox called production (fern#17876).

mod common;

use std::sync::{Arc, Mutex};

use common::{Reply, Server};
use futures::future::BoxFuture;
use reqwest::{Request, Response};
use serde_json::json;
use whop_sdk::api::resources::payments::direct::DirectClient;
use whop_sdk::api::resources::stats::time_series::TimeSeriesClient;
use whop_sdk::{
    ClientConfig, CreateDirectPaymentRequest, Environment, HttpClient, RequestExecutor,
    StatsTimeSeriesRetrieveQueryRequest, Whop,
};

const SANDBOX_API: &str = "https://sandbox-api.whop.com/api/v1";
const SANDBOX_VAULT: &str = "https://sandbox-vault-api.whop.com/api/v1";

#[derive(Default)]
struct Recorder(Mutex<Vec<String>>);

impl RequestExecutor for Recorder {
    fn execute(
        &self,
        request: Request,
    ) -> BoxFuture<'_, Result<Response, Box<dyn std::error::Error + Send + Sync>>> {
        self.0.lock().unwrap().push(request.url().to_string());
        Box::pin(async { Err("recorded, not sent".into()) })
    }
}

// Where the client a configuration builds sends an operation served on the API (a time series) and
// a vault-only one (a direct payment).
async fn sent_to(config: ClientConfig) -> (String, String) {
    let recorder = Arc::new(Recorder::default());
    let http_client = HttpClient::with_executor(recorder.clone(), config);
    let series = TimeSeriesClient {
        http_client: http_client.clone(),
    };
    let _ = series
        .retrieve("gmv", &StatsTimeSeriesRetrieveQueryRequest::default(), None)
        .await;
    let payment: CreateDirectPaymentRequest = serde_json::from_value(
        json!({ "billing_details": {}, "payment_method": { "type": "card" } }),
    )
    .unwrap();
    let _ = DirectClient { http_client }.create(&payment, None).await;
    let [api, vault] = recorder.0.lock().unwrap().clone().try_into().unwrap();
    (api, vault)
}

#[tokio::test]
async fn a_client_built_with_a_sandbox_base_url_sends_every_request_to_it() {
    let (api, vault) = sent_to(ClientConfig {
        base_url: SANDBOX_API.to_string(),
        ..Default::default()
    })
    .await;

    assert!(
        api.starts_with(&format!("{SANDBOX_API}/stats/time_series/gmv")),
        "{api}"
    );
    assert!(
        vault.starts_with(&format!("{SANDBOX_API}/payments/direct")),
        "{vault}"
    );
}

#[tokio::test]
async fn the_sandbox_environment_sends_each_operation_to_its_own_sandbox_host() {
    for config in [
        ClientConfig {
            environment: Some(Environment::sandbox()),
            ..Default::default()
        },
        ClientConfig {
            base_url: Environment::sandbox().url().to_string(),
            environment: Some(Environment::sandbox()),
            ..Default::default()
        },
    ] {
        let (api, vault) = sent_to(config).await;

        assert!(
            api.starts_with(&format!("{SANDBOX_API}/stats/time_series/gmv")),
            "{api}"
        );
        assert!(
            vault.starts_with(&format!("{SANDBOX_VAULT}/payments/direct")),
            "{vault}"
        );
    }
}

#[tokio::test]
async fn a_default_client_calls_production() {
    let (api, vault) = sent_to(ClientConfig::default()).await;

    assert!(
        api.starts_with("https://api.whop.com/api/v1/stats/time_series/gmv"),
        "{api}"
    );
    assert!(
        vault.starts_with("https://vault-api.whop.com/api/v1/payments/direct"),
        "{vault}"
    );
}

#[tokio::test]
async fn a_client_with_its_own_base_url_and_the_default_environment_reaches_that_server() {
    let server = Server::start(vec![Reply::status(200, r#"{"data":{"points":[]}}"#)]).await;
    let whop = Whop::new(ClientConfig {
        base_url: server.url(),
        token: Some("whop-token".to_string()),
        max_retries: 0,
        ..Default::default()
    })
    .unwrap();

    let series = whop
        .stats
        .time_series
        .retrieve("gmv", &StatsTimeSeriesRetrieveQueryRequest::default(), None)
        .await;

    assert!(series.is_ok(), "{series:?}");
    let [sent] = server.requests().try_into().unwrap();
    assert!(
        sent.target.starts_with("/api/v1/stats/time_series/gmv"),
        "{}",
        sent.target
    );
}
