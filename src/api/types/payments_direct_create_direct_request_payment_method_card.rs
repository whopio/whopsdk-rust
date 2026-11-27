pub use crate::prelude::*;

/// The card to charge. Present when `type` is `card`.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct CreateDirectRequestPaymentMethodCard {
    /// The card's raw fields. Sent to the vault host and tokenized before it reaches Whop; Whop's servers never receive the number.
    #[serde(default)]
    pub details: CreateDirectRequestPaymentMethodCardDetails,
    /// The network transaction id of the card's most recent customer-initiated transaction on another processor, when the caller brings a card it has charged before. Required for an `off_session` charge; on a setup it is kept with the saved card for its later charges. Up to 64 characters.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub network_transaction_id: Option<String>,
}

impl CreateDirectRequestPaymentMethodCard {
    pub fn builder() -> CreateDirectRequestPaymentMethodCardBuilder {
        <CreateDirectRequestPaymentMethodCardBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct CreateDirectRequestPaymentMethodCardBuilder {
    details: Option<CreateDirectRequestPaymentMethodCardDetails>,
    network_transaction_id: Option<String>,
}

impl CreateDirectRequestPaymentMethodCardBuilder {
    pub fn details(mut self, value: CreateDirectRequestPaymentMethodCardDetails) -> Self {
        self.details = Some(value);
        self
    }

    pub fn network_transaction_id(mut self, value: impl Into<String>) -> Self {
        self.network_transaction_id = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`CreateDirectRequestPaymentMethodCard`].
    /// This method will fail if any of the following fields are not set:
    /// - [`details`](CreateDirectRequestPaymentMethodCardBuilder::details)
    pub fn build(self) -> Result<CreateDirectRequestPaymentMethodCard, BuildError> {
        Ok(CreateDirectRequestPaymentMethodCard {
            details: self
                .details
                .ok_or_else(|| BuildError::missing_field("details"))?,
            network_transaction_id: self.network_transaction_id,
        })
    }
}
