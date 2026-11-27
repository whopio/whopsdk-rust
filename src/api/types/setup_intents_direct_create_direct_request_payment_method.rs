pub use crate::prelude::*;

/// The payment method to save, as the raw details the caller holds. Raw details are accepted only on the vault host, where Whop's vault tokenizes them in transit; the official SDKs route this operation there. Whop's own clients, which tokenize with the Basis Theory SDK, send the resulting token intent id to the regular host.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct CreateDirectRequestPaymentMethod2 {
    /// The card to save. Present when `type` is `card`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub card: Option<CreateDirectRequestPaymentMethodCard2>,
    /// The kind of payment method; the member named after it carries the credential.
    pub r#type: CreateDirectRequestPaymentMethodType2,
}

impl CreateDirectRequestPaymentMethod2 {
    pub fn builder() -> CreateDirectRequestPaymentMethod2Builder {
        <CreateDirectRequestPaymentMethod2Builder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct CreateDirectRequestPaymentMethod2Builder {
    card: Option<CreateDirectRequestPaymentMethodCard2>,
    r#type: Option<CreateDirectRequestPaymentMethodType2>,
}

impl CreateDirectRequestPaymentMethod2Builder {
    pub fn card(mut self, value: CreateDirectRequestPaymentMethodCard2) -> Self {
        self.card = Some(value);
        self
    }

    pub fn r#type(mut self, value: CreateDirectRequestPaymentMethodType2) -> Self {
        self.r#type = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`CreateDirectRequestPaymentMethod2`].
    /// This method will fail if any of the following fields are not set:
    /// - [`r#type`](CreateDirectRequestPaymentMethod2Builder::r#type)
    pub fn build(self) -> Result<CreateDirectRequestPaymentMethod2, BuildError> {
        Ok(CreateDirectRequestPaymentMethod2 {
            card: self.card,
            r#type: self
                .r#type
                .ok_or_else(|| BuildError::missing_field("r#type"))?,
        })
    }
}
