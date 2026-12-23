pub use crate::prelude::*;

/// The Basis Theory token that holds the card details.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct CreateSessionCardsResponseSession {
    /// When the session and the token expire, as an ISO 8601 timestamp.
    #[serde(default)]
    #[serde(with = "crate::core::flexible_datetime::offset")]
    pub expires_at: DateTime<FixedOffset>,
    /// Whether the card has a PIN, so you can offer to set one without reading the token. It is `null` when the token holds no PIN, or when the card issuer could not say.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub has_pin: Option<bool>,
    /// Whether the token holds the PIN. Only the cardholder of the card gets the PIN.
    #[serde(default)]
    pub pin_included: bool,
    /// The ID of the Basis Theory token. Retrieve it with your session key in Basis Theory Elements. Its data holds `number`, `cvc`, and `pin`.
    #[serde(default)]
    pub token_id: String,
}

impl CreateSessionCardsResponseSession {
    pub fn builder() -> CreateSessionCardsResponseSessionBuilder {
        <CreateSessionCardsResponseSessionBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct CreateSessionCardsResponseSessionBuilder {
    expires_at: Option<DateTime<FixedOffset>>,
    has_pin: Option<bool>,
    pin_included: Option<bool>,
    token_id: Option<String>,
}

impl CreateSessionCardsResponseSessionBuilder {
    pub fn expires_at(mut self, value: DateTime<FixedOffset>) -> Self {
        self.expires_at = Some(value);
        self
    }

    pub fn has_pin(mut self, value: bool) -> Self {
        self.has_pin = Some(value);
        self
    }

    pub fn pin_included(mut self, value: bool) -> Self {
        self.pin_included = Some(value);
        self
    }

    pub fn token_id(mut self, value: impl Into<String>) -> Self {
        self.token_id = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`CreateSessionCardsResponseSession`].
    /// This method will fail if any of the following fields are not set:
    /// - [`expires_at`](CreateSessionCardsResponseSessionBuilder::expires_at)
    /// - [`pin_included`](CreateSessionCardsResponseSessionBuilder::pin_included)
    /// - [`token_id`](CreateSessionCardsResponseSessionBuilder::token_id)
    pub fn build(self) -> Result<CreateSessionCardsResponseSession, BuildError> {
        Ok(CreateSessionCardsResponseSession {
            expires_at: self
                .expires_at
                .ok_or_else(|| BuildError::missing_field("expires_at"))?,
            has_pin: self.has_pin,
            pin_included: self
                .pin_included
                .ok_or_else(|| BuildError::missing_field("pin_included"))?,
            token_id: self
                .token_id
                .ok_or_else(|| BuildError::missing_field("token_id"))?,
        })
    }
}
