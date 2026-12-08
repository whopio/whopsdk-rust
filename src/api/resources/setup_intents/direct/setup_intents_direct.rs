use crate::api::*;
use crate::{ApiError, ClientConfig, HttpClient, RequestOptions};
use reqwest::Method;

pub struct DirectClient2 {
    pub http_client: HttpClient,
}

impl DirectClient2 {
    pub fn new(config: ClientConfig) -> Result<Self, ApiError> {
        Ok(Self {
            http_client: HttpClient::new(config.clone())?,
        })
    }

    /// Saves a card for later charges from card details you hold yourself, for integrators whose own systems are PCI compliant. Send this operation to the vault host, which tokenizes the card before it reaches Whop; the official SDKs route it there, and raw card details sent to the regular host are refused. The setup runs in the background: poll Retrieve setup status for its outcome and for anything the buyer must still do, such as 3D Secure. Once it succeeds, the saved payment method arrives on the `setup_intent.succeeded` webhook and in List payment methods for the member.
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
    ///         .setup_intents
    ///         .direct
    ///         .create(
    ///             &CreateDirectSetupIntentRequest {
    ///                 account_id: "biz_xxxxxxxxxxxxxx".to_string(),
    ///                 billing_details: CreateDirectRequestBillingDetails2 {
    ///                     address: CreateDirectRequestBillingDetailsAddress2 {
    ///                         country: "US".to_string(),
    ///                         postal_code: "94105".to_string(),
    ///                         ..Default::default()
    ///                     },
    ///                     email: "dana@shinetime.example".to_string(),
    ///                     name: "Dana Whitfield".to_string(),
    ///                     ..Default::default()
    ///                 },
    ///                 payment_method: CreateDirectRequestPaymentMethod2 {
    ///                     card: None,
    ///                     r#type: CreateDirectRequestPaymentMethodType2::Card,
    ///                 },
    ///                 currency: None,
    ///                 member_id: None,
    ///                 metadata: None,
    ///                 return_url: None,
    ///             },
    ///             None,
    ///         )
    ///         .await;
    /// }
    /// ```
    pub async fn create(
        &self,
        request: &CreateDirectSetupIntentRequest,
        options: Option<RequestOptions>,
    ) -> Result<SetupIntent, ApiError> {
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
            .service_url(|environment| environment.vault_url());
        self.http_client
            .execute_request_with_base_url(
                base_url,
                Method::POST,
                "setup_intents/direct",
                Some(serde_json::to_value(request).map_err(ApiError::Serialization)?),
                None,
                options,
            )
            .await
    }
}
