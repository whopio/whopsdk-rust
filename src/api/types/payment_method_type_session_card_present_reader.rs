pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct PaymentMethodTypeSessionCardPresentReader {
    /// The location the reader registers against. Pass it with `secret` when the reader connects. Treat the value as opaque.
    #[serde(default)]
    pub location_id: String,
    /// The merchant name the reader shows the buyer. It is the account's current name, or the person's name for a personal account. It is `Whop Tap to Pay` when no name is set. A test-mode session returns a fixed name. Pass it as the merchant display name when the reader connects.
    #[serde(default)]
    pub merchant_name: String,
    /// The account the reader settles payments on. Pass it with `secret` when the reader connects. `null` when Whop settles the payment in the seller's country. Treat the value as opaque.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub on_behalf_of_account: Option<String>,
    /// The platform the session was created for.
    pub platform: PaymentMethodTypeSessionCardPresentReaderPlatform,
    /// The short-lived secret the reader connects with. It expires after one hour. Create a new session for each reader connection. Treat the value as opaque.
    #[serde(default)]
    pub secret: String,
}

impl PaymentMethodTypeSessionCardPresentReader {
    pub fn builder() -> PaymentMethodTypeSessionCardPresentReaderBuilder {
        <PaymentMethodTypeSessionCardPresentReaderBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct PaymentMethodTypeSessionCardPresentReaderBuilder {
    location_id: Option<String>,
    merchant_name: Option<String>,
    on_behalf_of_account: Option<String>,
    platform: Option<PaymentMethodTypeSessionCardPresentReaderPlatform>,
    secret: Option<String>,
}

impl PaymentMethodTypeSessionCardPresentReaderBuilder {
    pub fn location_id(mut self, value: impl Into<String>) -> Self {
        self.location_id = Some(value.into());
        self
    }

    pub fn merchant_name(mut self, value: impl Into<String>) -> Self {
        self.merchant_name = Some(value.into());
        self
    }

    pub fn on_behalf_of_account(mut self, value: impl Into<String>) -> Self {
        self.on_behalf_of_account = Some(value.into());
        self
    }

    pub fn platform(mut self, value: PaymentMethodTypeSessionCardPresentReaderPlatform) -> Self {
        self.platform = Some(value);
        self
    }

    pub fn secret(mut self, value: impl Into<String>) -> Self {
        self.secret = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`PaymentMethodTypeSessionCardPresentReader`].
    /// This method will fail if any of the following fields are not set:
    /// - [`location_id`](PaymentMethodTypeSessionCardPresentReaderBuilder::location_id)
    /// - [`merchant_name`](PaymentMethodTypeSessionCardPresentReaderBuilder::merchant_name)
    /// - [`platform`](PaymentMethodTypeSessionCardPresentReaderBuilder::platform)
    /// - [`secret`](PaymentMethodTypeSessionCardPresentReaderBuilder::secret)
    pub fn build(self) -> Result<PaymentMethodTypeSessionCardPresentReader, BuildError> {
        Ok(PaymentMethodTypeSessionCardPresentReader {
            location_id: self
                .location_id
                .ok_or_else(|| BuildError::missing_field("location_id"))?,
            merchant_name: self
                .merchant_name
                .ok_or_else(|| BuildError::missing_field("merchant_name"))?,
            on_behalf_of_account: self.on_behalf_of_account,
            platform: self
                .platform
                .ok_or_else(|| BuildError::missing_field("platform"))?,
            secret: self
                .secret
                .ok_or_else(|| BuildError::missing_field("secret"))?,
        })
    }
}
