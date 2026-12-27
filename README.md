# Whop Rust Library

[![crates.io shield](https://img.shields.io/crates/v/whop_sdk)](https://crates.io/crates/whop_sdk)

The Whop SDK gives you typed access to the Whop API. Pass your API key to the client explicitly: the
client reads no key from the environment, so a client built without a key sends unauthenticated
requests and the API answers 401.

## Table of Contents

- [Documentation](#documentation)
- [Installation](#installation)
- [Reference](#reference)
- [Usage](#usage)
- [Environments](#environments)
- [Errors](#errors)
- [Live Reads](#live-reads)
- [OIDC Federation](#oidc-federation)
- [Verify a Webhook](#verify-a-webhook)
- [Advanced](#advanced)
  - [Retries](#retries)
  - [Additional Headers](#additional-headers)
  - [Additional Query String Parameters](#additional-query-string-parameters)
  - [Additional Body Properties](#additional-body-properties)
  - [Custom Client](#custom-client)
- [Contributing](#contributing)

## Documentation

API reference documentation is available [here](https://docs.whop.com/api-reference).

## Installation

Add this to your `Cargo.toml`:

```toml
[dependencies]
whop_sdk = "2.9.0"
```

Or install via cargo:

```sh
cargo add whop_sdk
```

The crate needs Rust 1.88 or newer. Moving from 1.x? See
[MIGRATING.md](https://github.com/whopio/whopsdk-rust/blob/HEAD/MIGRATING.md).

The client is generated for the whole API, so compiling it takes a lot of memory: one compile of the
crate peaks near 15 GB. Turning off its debug info in your own build trims that a little:

```toml
[profile.dev.package.whop_sdk]
debug = 0
```

## Reference

A full reference for this library is available [here](https://github.com/whopio/whopsdk-rust/blob/HEAD/reference.md).

## Usage

Instantiate and use the client with the following:

```rust
use whop_sdk::prelude::*;

#[tokio::main]
async fn main() {
    let config = ClientConfig {
        token: Some("<token>".to_string()),
        ..Default::default()
    };
    let client = Whop::new(config).expect("Failed to build client");
    let user = client
        .users
        .retrieve("user_xxxxxxxxxxxxx", &UsersRetrieveQueryRequest::default(), None)
        .await;
}
```

## Environments

A client calls production unless you pick another environment. Each environment carries the URL of
the API and of the vault that card details are posted to, and every request goes to the one its
operation is served on:

```rust
use whop_sdk::prelude::*;

let client = ApiClientBuilder::default()
    .environment(Environment::sandbox())
    .token("<token>")
    .build()?;
```

A `base_url` you set yourself takes every request, the vault-only operations included:

```rust
let config = ClientConfig {
    base_url: "https://sandbox-api.whop.com/api/v1".to_string(),
    token: Some("<token>".to_string()),
    ..Default::default()
};
```

## Errors

A non-success status returns the error its status declares, such as `ApiError::NotFoundError`, or
`ApiError::Http` with the status for one the API does not declare.

```rust
match client.users.retrieve("user_xxxxxxxxxxxxx", &UsersRetrieveQueryRequest::default(), None).await {
    Ok(user) => println!("{user:?}"),
    Err(ApiError::NotFoundError { message, .. }) => println!("No such user: {message}"),
    Err(error) => println!("{error}"),
}
```

## Live Reads

A read the API can stream has `watch` and `wait_for` beside it on its client (`watch_<read>` and
`wait_for_<read>` for a read not named `retrieve`). They take exactly the read's parameters, then
their own options. `watch` is a `futures::Stream` of the read's answer now and each time it changes;
dropping it closes its connection:

```rust
use std::time::Duration;

use futures::StreamExt;
use whop_sdk::live::{WaitForOptions, WatchOptions};
use whop_sdk::prelude::*;

let request = StatsTimeSeriesRetrieveQueryRequest {
    account_id: Some("biz_xxxxxxxxxxxxx".to_string()),
    from: "2026-11-01".to_string(),
    to: "2026-11-30".to_string(),
    ..Default::default()
};

let mut series = client.stats.time_series.watch("gmv_usd", &request, None, WatchOptions::default());
let stop = series.stop_handle();
while let Some(answer) = series.next().await {
    println!("{:?}", answer?.data.points);
}

let series = client
    .stats
    .time_series
    .wait_for(
        "gmv_usd",
        &request,
        None,
        |series| series.data.complete == Some(true),
        WaitForOptions::default().timeout(Duration::from_secs(120)),
    )
    .await?;
```

`stop.stop()` ends the stream from any thread or task, closing its connection, and a loop waiting on
it ends. `WatchOptions` takes `max_backoff` and `on_disconnect`; `WaitForOptions` also takes
`fail_when` and `timeout`. A stream reconnects on its own after a drop, and ends when the read stops
being live. `whop_sdk::live` has the details.

`watch` asks the API to send only what changed and applies it, so each answer is still the whole
answer.

## OIDC Federation

A workload can trade its cloud provider's OIDC identity token for short-lived Whop access tokens
instead of holding an API key. The client exchanges the identity token with its own environment, and
renews the access token before it expires:

```rust
use whop_sdk::oidc::{IdentityToken, TokenProvider};
use whop_sdk::ApiClientBuilder;

let client = ApiClientBuilder::default()
    .token_provider(TokenProvider::new("aurl_xxxxxxxxxxxxx", IdentityToken::github_actions()))
    .build()?;
```

`IdentityToken::github_actions()` asks GitHub for the job's token through the
`ACTIONS_ID_TOKEN_REQUEST_URL` and `ACTIONS_ID_TOKEN_REQUEST_TOKEN` variables that a job with
`id-token: write` has. `IdentityToken::google_cloud()` asks the Google Cloud metadata server, and
`IdentityToken::from_fn` calls a function of yours. A request whose exchange failed returns
`ApiError::Oidc`, whose `retry_at` is when the client exchanges again.

## Verify a Webhook

`helpers::verify_webhook` checks the signature Whop sends with every webhook delivery and returns
the parsed body. Pass the raw request body, its headers and the endpoint's `ws_` signing secret
exactly as Whop shows it:

```rust
use whop_sdk::helpers::verify_webhook;

let event = verify_webhook(&body, headers, &webhook_secret)?;
println!("{}", event["type"]);
```

A missing signature header, a signature that does not match, or a timestamp more than five minutes
from now returns a `WebhookVerificationError`.

## Advanced

### Retries

A request is retried with exponential backoff when it answers 408, 429 or a 5xx status, up to the
client's `max_retries` (default 3). Set it per request with `RequestOptions`:

```rust
let user = client
    .users
    .retrieve(
        "user_xxxxxxxxxxxxx",
        &UsersRetrieveQueryRequest::default(),
        Some(RequestOptions::new().max_retries(5)),
    )
    .await;
```

### Additional Headers

```rust
let options = RequestOptions::new().additional_header("X-Custom-Header", "custom-value");
```

### Additional Query String Parameters

```rust
let options = RequestOptions::new().additional_query_param("filter", "active");
```

### Additional Body Properties

A property set here is sent as-is in a JSON or form body and overrides a field of the same name; an
endpoint with no body sends a JSON object of these properties alone.

```rust
let options = RequestOptions::new().additional_body_param("beta_feature", true);
```

### Custom Client

The SDK builds its own `reqwest` client unless `ClientConfig.reqwest_client` (or
`ApiClientBuilder::reqwest_client`) supplies one, for custom root certificates, client
certificates, proxies or connection tuning. It is used as-is; authentication, headers and retries
are still the SDK's.

```rust
let reqwest_client = reqwest::Client::builder()
    .add_root_certificate(reqwest::Certificate::from_pem(&std::fs::read("ca.pem")?)?)
    .build()?;
let config = ClientConfig {
    reqwest_client: Some(reqwest_client),
    ..Default::default()
};
```

## Contributing

This repository is built from Whop's monorepo: the client is generated from the Whop API's OpenAPI
document, and every build replaces this repository's contents. Open an issue here to report a
problem or ask for a change.
