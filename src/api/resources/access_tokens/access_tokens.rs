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
                .or_insert_with(|| "2026-12-09-2".to_string());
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

    /// Creates a short-lived OIDC identity token for the app, account, or user that owns your API key, or for the user of your OAuth token. Send it to a service outside Whop to prove who is calling, with no shared secret. The `runtime` claim says where your code runs. It is `whop` when your app's server on Whop hosting created the token, and `external` for any other credential. A `whop` token also has `env`, which is `production` for the live build and `preview` for any other build, and `app_build_id`, the build that runs. The `sub` claim joins these as `key:value` segments, from the runtime to the environment. An app on Whop hosting gets `runtime:whop:account:biz_xxxxxxxxxxxxx:app:app_xxxxxxxxxxxxx:env:production`. The same app's API key used anywhere else gets `runtime:external:account:biz_xxxxxxxxxxxxx:app:app_xxxxxxxxxxxxx`. An account API key gets `runtime:external:account:biz_xxxxxxxxxxxxx`, and a user API key gets `runtime:external:user:user_xxxxxxxxxxxxx`. A service that matches a subject by prefix must end the prefix on a full segment and its `:`. An OAuth token gets `runtime:external:client:app_xxxxxxxxxxxxx:client_type:public:user:user_xxxxxxxxxxxxx`, and the token needs the `identity_token:create` scope. Its `client_id` claim is the app that the user approved. Its `client_type` claim is `confidential` when that app has a client secret, and `public` when it has none. A `public` app cannot prove that it made the request, so its `client_id` shows only which app the user approved. A service must accept a token with a `client_id` only from an app that it trusts. The `account_id`, `app_id`, `user_id`, `client_id` and `client_type` claims carry the same values one by one. The `typ` claim is always `identity`, which no other Whop token carries. The `api_key_id` claim is the API key that created the token, and a token from an OAuth token has none. To prove what your credential can reach, send `resource_id` and `permissions`. Whop checks that your credential holds each permission on that resource, as `GET /permissions` reports. The token then has the `resource_id` and `permissions` claims. An OAuth token proves only the permissions that its own scopes cover. These two claims do not change the `sub` claim, and a token without them proves no access. The `iss` claim is `https://api.whop.com`, and the service finds the signing keys through `https://api.whop.com/.well-known/openid-configuration`. Your app's server on Whop hosting can call this endpoint with no key of its own. A session or a token created from an API key cannot create an identity token.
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
    ///                 permissions: None,
    ///                 resource_id: None,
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
                .or_insert_with(|| "2026-12-09-2".to_string());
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
