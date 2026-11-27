pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct CapturePaymentsRequest {
    /// The amount to capture, in the payment's currency. It must equal the payment's `total`, and defaults to it. The total moves away from the authorized amount only when a `card_present` payment's line items change after the card was authorized.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub amount: Option<f64>,
    /// Keys and values added to the payment's `metadata` once it is captured, such as the file of the buyer's signature. Only for an in-person payment created with `capture: false`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub metadata: Option<HashMap<String, Option<String>>>,
}

impl CapturePaymentsRequest {
    pub fn builder() -> CapturePaymentsRequestBuilder {
        <CapturePaymentsRequestBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct CapturePaymentsRequestBuilder {
    amount: Option<f64>,
    metadata: Option<HashMap<String, Option<String>>>,
}

impl CapturePaymentsRequestBuilder {
    pub fn amount(mut self, value: f64) -> Self {
        self.amount = Some(value);
        self
    }

    pub fn metadata(mut self, value: HashMap<String, Option<String>>) -> Self {
        self.metadata = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`CapturePaymentsRequest`].
    pub fn build(self) -> Result<CapturePaymentsRequest, BuildError> {
        Ok(CapturePaymentsRequest {
            amount: self.amount,
            metadata: self.metadata,
        })
    }
}
