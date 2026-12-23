use crate::api::*;
use crate::{ApiError, ClientConfig, HttpClient, QueryBuilder, RequestOptions};
use reqwest::Method;

pub struct ResourcesClient {
    pub http_client: HttpClient,
}

impl ResourcesClient {
    pub fn new(config: ClientConfig) -> Result<Self, ApiError> {
        Ok(Self {
            http_client: HttpClient::new(config.clone())?,
        })
    }

    /// Lists what a connected account can link to a customer with `external_resources` on `PATCH /members/{id}`. For Slack, the `chat` resources are the channels the teammate who connected it is in. Only that teammate can list them.
    ///
    /// # Arguments
    ///
    /// * `id` - The connected Slack account, prefixed `sacc_`.
    /// * `account_id` - The account the external account is connected to, prefixed `biz_`.
    /// * `type_` - Only list resources of this type. Optional when the account's platform has one type.
    /// * `first` - Number of results to return from the start of the range.
    /// * `after` - Return results after this cursor. Use `page_info.end_cursor` from the previous response to fetch the next page.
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
    ///         .external_accounts
    ///         .resources
    ///         .list(
    ///             &"id".to_string(),
    ///             &ExternalAccountsResourcesListQueryRequest {
    ///                 account_id: "account_id".to_string(),
    ///                 r#type: None,
    ///                 first: None,
    ///                 after: None,
    ///             },
    ///             None,
    ///         )
    ///         .await;
    /// }
    /// ```
    pub async fn list(
        &self,
        id: &str,
        request: &ExternalAccountsResourcesListQueryRequest,
        options: Option<RequestOptions>,
    ) -> Result<ListResourcesResponse, ApiError> {
        let options = {
            let mut o = options.unwrap_or_default();
            o.additional_headers
                .entry("Api-Version-Date".to_string())
                .or_insert_with(|| "2026-12-22-1".to_string());
            Some(o)
        };
        let base_url = self
            .http_client
            .config()
            .service_url(|environment| environment.api_url());
        self.http_client
            .execute_request_with_base_url(
                base_url,
                Method::GET,
                &format!("external_accounts/{}/resources", id),
                None,
                QueryBuilder::new()
                    .string("account_id", request.account_id.clone())
                    .serialize("type", request.r#type.clone())
                    .int("first", request.first.clone())
                    .string("after", request.after.clone())
                    .build(),
                options,
            )
            .await
    }
}
