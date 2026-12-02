pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct AttachBuyerPaymentsRequest {
    /// The buyer's email address, as the buyer gave it at the point of sale.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub email: Option<String>,
}

impl AttachBuyerPaymentsRequest {
    pub fn builder() -> AttachBuyerPaymentsRequestBuilder {
        <AttachBuyerPaymentsRequestBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct AttachBuyerPaymentsRequestBuilder {
    email: Option<String>,
}

impl AttachBuyerPaymentsRequestBuilder {
    pub fn email(mut self, value: impl Into<String>) -> Self {
        self.email = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`AttachBuyerPaymentsRequest`].
    pub fn build(self) -> Result<AttachBuyerPaymentsRequest, BuildError> {
        Ok(AttachBuyerPaymentsRequest { email: self.email })
    }
}
