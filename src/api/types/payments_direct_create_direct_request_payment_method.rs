pub use crate::prelude::*;

/// The payment method to charge, as the raw details the caller holds. Raw details are accepted only on the vault host, where Whop's vault tokenizes them in transit; the official SDKs route this operation there. Whop's own clients, which tokenize with the Basis Theory SDK, send the resulting token intent id to the regular host.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct CreateDirectRequestPaymentMethod {
    /// The card to charge. Present when `type` is `card`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub card: Option<CreateDirectRequestPaymentMethodCard>,
    /// The kind of payment method; the member named after it carries the credential.
    pub r#type: CreateDirectRequestPaymentMethodType,
}

impl CreateDirectRequestPaymentMethod {
    pub fn builder() -> CreateDirectRequestPaymentMethodBuilder {
        <CreateDirectRequestPaymentMethodBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct CreateDirectRequestPaymentMethodBuilder {
    card: Option<CreateDirectRequestPaymentMethodCard>,
    r#type: Option<CreateDirectRequestPaymentMethodType>,
}

impl CreateDirectRequestPaymentMethodBuilder {
    pub fn card(mut self, value: CreateDirectRequestPaymentMethodCard) -> Self {
        self.card = Some(value);
        self
    }

    pub fn r#type(mut self, value: CreateDirectRequestPaymentMethodType) -> Self {
        self.r#type = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`CreateDirectRequestPaymentMethod`].
    /// This method will fail if any of the following fields are not set:
    /// - [`r#type`](CreateDirectRequestPaymentMethodBuilder::r#type)
    pub fn build(self) -> Result<CreateDirectRequestPaymentMethod, BuildError> {
        Ok(CreateDirectRequestPaymentMethod {
            card: self.card,
            r#type: self
                .r#type
                .ok_or_else(|| BuildError::missing_field("r#type"))?,
        })
    }
}
