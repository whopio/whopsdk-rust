use crate::api::*;
use crate::{ApiError, ClientConfig, HttpClient, QueryBuilder, RequestOptions};
use reqwest::Method;

pub struct PaymentMethodTypesClient {
    pub http_client: HttpClient,
}

impl PaymentMethodTypesClient {
    pub fn new(config: ClientConfig) -> Result<Self, ApiError> {
        Ok(Self {
            http_client: HttpClient::new(config.clone())?,
        })
    }

    /// Returns whether the account can collect in-person payments with Tap to Pay on the named platform. `status` is `active` when the account can collect, and `needs_onboarding` when it is eligible but not enabled yet. It is `pending` while Whop enables card payments on the account, and `unsupported` otherwise. Tap to Pay is offered in different countries on each platform.
    ///
    /// # Arguments
    ///
    /// * `account_id` - The account (`biz_`) to answer for. Defaults to the caller's own account.
    /// * `platform` - The Tap to Pay platform to answer for.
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
    ///         .payment_method_types
    ///         .retrieve_card_present_onboarding(
    ///             &RetrieveCardPresentOnboardingQueryRequest {
    ///                 platform: RetrieveCardPresentOnboardingPaymentMethodTypesRequestPlatform::Ios,
    ///                 account_id: None,
    ///             },
    ///             None,
    ///         )
    ///         .await;
    /// }
    /// ```
    pub async fn retrieve_card_present_onboarding(
        &self,
        request: &RetrieveCardPresentOnboardingQueryRequest,
        options: Option<RequestOptions>,
    ) -> Result<CardPresentOnboarding, ApiError> {
        let options = {
            let mut o = options.unwrap_or_default();
            o.additional_headers
                .entry("Api-Version-Date".to_string())
                .or_insert_with(|| "2026-12-08-1".to_string());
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
                "payment_method_types/card_present/onboarding",
                None,
                QueryBuilder::new()
                    .string("account_id", request.account_id.clone())
                    .serialize("platform", Some(request.platform.clone()))
                    .build(),
                options,
            )
            .await
    }

    /// Deprecated. Set `card_present_enabled` to `true` with `PATCH /accounts/{account_id}/preferences` instead. Requests in-person payments with Tap to Pay for the account, and returns the onboarding state. Whop checks the payment account that the account collects on before it records the request. When the account is eligible, the request enables Tap to Pay, so the returned state moves past `needs_onboarding`. A repeated request returns the current state. Requires the `payout:account:update` scope, because the request changes how the account takes money. A retry with the same `Idempotency-Key` returns the first response, including a refusal. After you fix the cause of a refusal, send the request again with a new key.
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
    ///         .payment_method_types
    ///         .request_card_present_onboarding(
    ///             &RequestCardPresentOnboardingPaymentMethodTypesRequest {
    ///                 platform: RequestCardPresentOnboardingPaymentMethodTypesRequestPlatform::Ios,
    ///                 account_id: None,
    ///             },
    ///             None,
    ///         )
    ///         .await;
    /// }
    /// ```
    pub async fn request_card_present_onboarding(
        &self,
        request: &RequestCardPresentOnboardingPaymentMethodTypesRequest,
        options: Option<RequestOptions>,
    ) -> Result<CardPresentOnboarding, ApiError> {
        let options = {
            let mut o = options.unwrap_or_default();
            o.additional_headers
                .entry("Api-Version-Date".to_string())
                .or_insert_with(|| "2026-12-08-1".to_string());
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
                "payment_method_types/card_present/onboarding",
                Some(serde_json::to_value(request).map_err(ApiError::Serialization)?),
                None,
                options,
            )
            .await
    }

    /// Creates the short-lived credentials a device needs to collect in-person payments for the account. The credentials let a device collect payments for the account, so the caller must hold `payment:charge` on it. Create a new session for each reader connection.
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
    ///         .payment_method_types
    ///         .create_card_present_session(
    ///             &CreateCardPresentSessionPaymentMethodTypesRequest {
    ///                 account_id: "biz_xxxxxxxxxxxxxx".to_string(),
    ///                 platform: CreateCardPresentSessionPaymentMethodTypesRequestPlatform::Ios,
    ///             },
    ///             None,
    ///         )
    ///         .await;
    /// }
    /// ```
    pub async fn create_card_present_session(
        &self,
        request: &CreateCardPresentSessionPaymentMethodTypesRequest,
        options: Option<RequestOptions>,
    ) -> Result<CreateCardPresentSessionPaymentMethodTypesResponse, ApiError> {
        let options = {
            let mut o = options.unwrap_or_default();
            o.additional_headers
                .entry("Api-Version-Date".to_string())
                .or_insert_with(|| "2026-12-08-1".to_string());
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
                "payment_method_types/card_present/session",
                Some(serde_json::to_value(request).map_err(ApiError::Serialization)?),
                None,
                options,
            )
            .await
    }
}
