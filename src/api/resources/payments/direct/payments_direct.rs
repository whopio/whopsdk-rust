use crate::api::*;
use crate::{ApiError, ClientConfig, HttpClient, RequestOptions};
use reqwest::Method;

pub struct DirectClient {
    pub http_client: HttpClient,
}

impl DirectClient {
    pub fn new(config: ClientConfig) -> Result<Self, ApiError> {
        Ok(Self {
            http_client: HttpClient::new(config.clone())?,
        })
    }

    /// Charges a buyer for a variant from card details you hold yourself, for integrators whose own systems are PCI compliant. Card details are accepted only on the vault host, which tokenizes the card before it reaches Whop; the official SDKs route this operation there, and raw card details sent to the regular host are refused. Collection runs in the background, so the response is the payment as created, not its outcome: poll Retrieve payment status for how far it has got and what the buyer must still do, such as 3D Secure.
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
    ///         .payments
    ///         .direct
    ///         .create(
    ///             &CreateDirectPaymentRequest {
    ///                 account_id: "biz_xxxxxxxxxxxxxx".to_string(),
    ///                 billing_details: CreateDirectRequestBillingDetails {
    ///                     address: CreateDirectRequestBillingDetailsAddress {
    ///                         country: "US".to_string(),
    ///                         postal_code: "94105".to_string(),
    ///                         ..Default::default()
    ///                     },
    ///                     email: "dana@shinetime.example".to_string(),
    ///                     name: "Dana Whitfield".to_string(),
    ///                     ..Default::default()
    ///                 },
    ///                 payment_method: CreateDirectRequestPaymentMethod {
    ///                     card: None,
    ///                     r#type: CreateDirectRequestPaymentMethodType::Card,
    ///                 },
    ///                 promo_code: None,
    ///                 promo_code_id: None,
    ///                 variant: None,
    ///                 variant_id: None,
    ///                 affiliate_code: None,
    ///                 auto_capture_after_minutes: None,
    ///                 capture: None,
    ///                 line_items: None,
    ///                 member_id: None,
    ///                 metadata: None,
    ///                 off_session: None,
    ///                 plan: None,
    ///                 plan_id: None,
    ///                 quote_id: None,
    ///                 return_url: None,
    ///                 setup_future_usage: None,
    ///                 statement_descriptor: None,
    ///             },
    ///             None,
    ///         )
    ///         .await;
    /// }
    /// ```
    pub async fn create(
        &self,
        request: &CreateDirectPaymentRequest,
        options: Option<RequestOptions>,
    ) -> Result<Payment, ApiError> {
        let options = {
            let mut o = options.unwrap_or_default();
            o.additional_headers
                .entry("Api-Version-Date".to_string())
                .or_insert_with(|| "2026-12-08-2".to_string());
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
                "payments/direct",
                Some(serde_json::to_value(request).map_err(ApiError::Serialization)?),
                None,
                options,
            )
            .await
    }
}
