use crate::api::*;
use crate::{ApiError, ClientConfig, HttpClient, QueryBuilder, RequestOptions};
use reqwest::Method;

pub struct SuspensionAppealsClient {
    pub http_client: HttpClient,
}

impl SuspensionAppealsClient {
    pub fn new(config: ClientConfig) -> Result<Self, ApiError> {
        Ok(Self {
            http_client: HttpClient::new(config.clone())?,
        })
    }

    /// Submits an appeal for one direct subaccount using a platform account API key with company:suspend_child. First retrieve the appeal context and copy its account IDs and suspension timestamps into the submission. Submitting accepts the declaration returned by the context. Provide written business answers or a private video uploaded through POST /files with the same platform account. Supporting files must also be private and uploaded by that platform. One appeal is accepted per suspension. Submission does not reinstate the account. Use Idempotency-Key to safely retry, and retrieve the context to check the decision.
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
    ///         .suspension_appeals
    ///         .create(
    ///             &CreateSuspensionAppealsRequest {
    ///                 suspension_appeal_submission:
    ///                     CreateSuspensionAppealsRequestSuspensionAppealSubmission {
    ///                         accounts: vec![
    ///                             CreateSuspensionAppealsRequestSuspensionAppealSubmissionAccountsItem {
    ///                                 id: "biz_xxxxxxxxxxxxxx".to_string(),
    ///                                 suspended_at: "2026-01-01T12:00:00.000Z".to_string(),
    ///                                 ..Default::default()
    ///                             },
    ///                         ],
    ///                         ..Default::default()
    ///                     },
    ///                 account_id: None,
    ///             },
    ///             None,
    ///         )
    ///         .await;
    /// }
    /// ```
    pub async fn create(
        &self,
        request: &CreateSuspensionAppealsRequest,
        options: Option<RequestOptions>,
    ) -> Result<SuspensionAppeal, ApiError> {
        let options = {
            let mut o = options.unwrap_or_default();
            o.additional_headers
                .entry("Api-Version-Date".to_string())
                .or_insert_with(|| "2026-12-04-2".to_string());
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
                "suspension_appeals",
                Some(serde_json::to_value(request).map_err(ApiError::Serialization)?),
                None,
                options,
            )
            .await
    }

    /// Returns appeal eligibility, the declaration accepted on submission, and optional fulfillment evidence requests for a direct subaccount. Requires a platform account API key with company:suspend_child and account_id. Only the requested subaccount is included. After submission, use this endpoint to read the appeal status and decision.
    ///
    /// # Arguments
    ///
    /// * `account_id` - Direct subaccount ID, prefixed biz_. Required for platform API keys. Whop sessions may omit it for a personal appeal.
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
    ///         .suspension_appeals
    ///         .context(
    ///             &ContextQueryRequest {
    ///                 ..Default::default()
    ///             },
    ///             None,
    ///         )
    ///         .await;
    /// }
    /// ```
    pub async fn context(
        &self,
        request: &ContextQueryRequest,
        options: Option<RequestOptions>,
    ) -> Result<SuspensionAppealContext, ApiError> {
        let options = {
            let mut o = options.unwrap_or_default();
            o.additional_headers
                .entry("Api-Version-Date".to_string())
                .or_insert_with(|| "2026-12-04-2".to_string());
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
                "suspension_appeals/context",
                None,
                QueryBuilder::new()
                    .string("account_id", request.account_id.clone())
                    .build(),
                options,
            )
            .await
    }
}
