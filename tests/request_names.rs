//! Fern's Rust generator names a request body after its method and last resource, keeps every
//! request type in one module, and when two operations share that name renames the second type but
//! leaves its method taking the first: `users.preferences.update` took
//! `accounts.preferences.update`'s `UpdatePreferencesRequest` (#32796). The pipeline names each such
//! body after its operation, so each method below takes a type of its own, and sends that type's
//! fields to its own path.

mod common;

use common::{Reply, Server};
use serde_json::{json, Value};
use whop_sdk::{
    ApiClientBuilder, CreateDirectPaymentRequest, CreateDirectSetupIntentRequest,
    UpdateAccountPreferencesRequest, UpdateUserPreferencesRequest, Whop,
};

async fn recording(replies: usize) -> (Server, Whop) {
    let server = Server::start(vec![
        Reply::status(
            422,
            r#"{"error":{"message":"recorded"}}"#
        );
        replies
    ])
    .await;
    let whop = ApiClientBuilder::new(server.url())
        .token("whop-token")
        .max_retries(0)
        .build()
        .unwrap();
    (server, whop)
}

fn sent(server: &Server) -> Vec<(String, String, Value)> {
    server
        .requests()
        .into_iter()
        .map(|request| {
            let body = serde_json::from_slice(&request.body).unwrap_or(Value::Null);
            (request.method, request.target, body)
        })
        .collect()
}

#[tokio::test]
async fn the_user_and_account_preference_updates_each_send_their_own_body() {
    let (server, whop) = recording(2).await;

    let user = UpdateUserPreferencesRequest {
        terms_accepted: Some(true),
        ..Default::default()
    };
    let account = UpdateAccountPreferencesRequest {
        cancellation_emails: Some(false),
        ..Default::default()
    };
    let _ = whop.users.preferences.update(&user, None).await;
    let _ = whop
        .accounts
        .preferences
        .update("biz_xxxxxxxxxxxxx", &account, None)
        .await;

    assert_eq!(
        sent(&server),
        [
            (
                "PATCH".to_string(),
                "/api/v1/users/me/preferences".to_string(),
                json!({ "terms_accepted": true })
            ),
            (
                "PATCH".to_string(),
                "/api/v1/accounts/biz_xxxxxxxxxxxxx/preferences".to_string(),
                json!({ "cancellation_emails": false })
            ),
        ]
    );
}

#[tokio::test]
async fn the_direct_payment_and_setup_intent_each_send_their_own_body() {
    let (server, whop) = recording(2).await;

    let required = json!({ "billing_details": {}, "payment_method": { "type": "card" } });
    let payment = CreateDirectPaymentRequest {
        capture: Some(false),
        ..serde_json::from_value(required).unwrap()
    };
    let setup_intent = CreateDirectSetupIntentRequest {
        currency: Some("usd".to_string()),
        ..serde_json::from_value(json!({ "account_id": "biz_xxxxxxxxxxxxx", "billing_details": {}, "payment_method": { "type": "card" } })).unwrap()
    };
    let _ = whop.payments.direct.create(&payment, None).await;
    let _ = whop.setup_intents.direct.create(&setup_intent, None).await;

    let requests = sent(&server);
    let [(_, payment_path, payment_body), (_, setup_intent_path, setup_intent_body)] =
        requests.as_slice()
    else {
        panic!("{requests:?}");
    };
    assert_eq!(payment_path, "/api/v1/payments/direct");
    assert_eq!(payment_body["capture"], json!(false));
    assert!(payment_body.get("currency").is_none(), "{payment_body}");
    assert_eq!(setup_intent_path, "/api/v1/setup_intents/direct");
    assert_eq!(setup_intent_body["currency"], json!("usd"));
    assert!(
        setup_intent_body.get("capture").is_none(),
        "{setup_intent_body}"
    );
}
