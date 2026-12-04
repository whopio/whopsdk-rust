use crate::api::*;
use crate::{ApiError, ClientConfig, HttpClient, RequestOptions};
use reqwest::Method;

pub struct AccessTokensClient {
    pub http_client: HttpClient,
}

impl AccessTokensClient {
    pub fn new(config: ClientConfig) -> Result<Self, ApiError> {
        Ok(Self {
            http_client: HttpClient::new(config.clone())?,
        })
    }

    /// Creates a short-lived access token for Whop's web and mobile embedded components. With API key authentication, pass `account_id` or `user_id`; with OAuth, the token is issued for the OAuth user.
    ///
    /// # Arguments
    ///
    /// * `options` - Additional request options such as headers, timeout, etc.
    ///
    /// # Returns
    ///
    /// JSON response from the API
    ///
    /// # Examples
    ///
    /// ```no_run
    /// use whop_sdk::prelude::*;
    ///
    /// #[tokio::main]
    /// async fn main() {
    ///     let config = ClientConfig {
    ///         token: Some("<token>".to_string()),
    ///         ..Default::default()
    ///     };
    ///     let client = Whop::new(config).expect("Failed to build client");
    ///     client
    ///         .access_tokens
    ///         .create(
    ///             &CreateAccessTokensRequest {
    ///                 ..Default::default()
    ///             },
    ///             None,
    ///         )
    ///         .await;
    /// }
    /// ```
    pub async fn create(
        &self,
        request: &CreateAccessTokensRequest,
        options: Option<RequestOptions>,
    ) -> Result<AccessToken, ApiError> {
        let options = {
            let mut o = options.unwrap_or_default();
            o.additional_headers
                .entry("Api-Version-Date".to_string())
                .or_insert_with(|| "2026-12-03-2".to_string());
            Some(o)
        };
        let base_url = self
            .http_client
            .config()
            .service_url(|environment| environment.api_url());
        self.http_client
            .execute_request_with_base_url(
                base_url,
                Method::POST,
                "access_tokens",
                Some(serde_json::to_value(request).map_err(ApiError::Serialization)?),
                None,
                options,
            )
            .await
    }

    /// Creates a short-lived OIDC identity token for the app, account, or user that owns your API key. Send it to a service outside Whop to prove who is calling, with no shared secret. The `runtime` claim says where your code runs. It is `whop` when your app's server on Whop hosting created the token, and `external` for an API key used anywhere else. A `whop` token also has `env`, which is `production` for the live build and `preview` for any other build, and `app_build_id`, the build that runs. The `sub` claim joins these as `key:value` segments, from the runtime to the environment. An app on Whop hosting gets `runtime:whop:account:biz_xxxxxxxxxxxxx:app:app_xxxxxxxxxxxxx:env:production`. The same app's API key used anywhere else gets `runtime:external:account:biz_xxxxxxxxxxxxx:app:app_xxxxxxxxxxxxx`. An account API key gets `runtime:external:account:biz_xxxxxxxxxxxxx`, and a user API key gets `runtime:external:user:user_xxxxxxxxxxxxx`. A service that matches a subject by prefix must end the prefix on a full segment and its `:`. The `account_id`, `app_id` and `user_id` claims carry the same IDs one by one. The `typ` claim is always `identity`, which no other Whop token carries. The `api_key_id` claim is the API key that created the token. The `iss` claim is `https://api.whop.com`, and the service finds the signing keys through `https://api.whop.com/.well-known/openid-configuration`. Your app's server on Whop hosting can call this endpoint with no key of its own. A session, an OAuth token, or a token created from an API key cannot create an identity token.
    ///
    /// # Arguments
    ///
    /// * `options` - Additional request options such as headers, timeout, etc.
    ///
    /// # Returns
    ///
    /// JSON response from the API
    ///
    /// # Examples
    ///
    /// ```no_run
    /// use whop_sdk::prelude::*;
    ///
    /// #[tokio::main]
    /// async fn main() {
    ///     let config = ClientConfig {
    ///         token: Some("<token>".to_string()),
    ///         ..Default::default()
    ///     };
    ///     let client = Whop::new(config).expect("Failed to build client");
    ///     client
    ///         .access_tokens
    ///         .identity(
    ///             &IdentityAccessTokensRequest {
    ///                 audience: "https://database.example.com".to_string(),
    ///             },
    ///             None,
    ///         )
    ///         .await;
    /// }
    /// ```
    pub async fn identity(
        &self,
        request: &IdentityAccessTokensRequest,
        options: Option<RequestOptions>,
    ) -> Result<IdentityAccessTokensResponse, ApiError> {
        let options = {
            let mut o = options.unwrap_or_default();
            o.additional_headers
                .entry("Api-Version-Date".to_string())
                .or_insert_with(|| "2026-12-03-2".to_string());
            Some(o)
        };
        let base_url = self
            .http_client
            .config()
            .service_url(|environment| environment.api_url());
        self.http_client
            .execute_request_with_base_url(
                base_url,
                Method::POST,
                "access_tokens/identity",
                Some(serde_json::to_value(request).map_err(ApiError::Serialization)?),
                None,
                options,
            )
            .await
    }
}
