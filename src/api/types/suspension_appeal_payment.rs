pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct SuspensionAppealPayment {
    /// The business that received this payment.
    #[serde(default)]
    pub account_name: String,
    /// The paying customer's email address.
    #[serde(default)]
    pub customer_email: String,
    /// The paying customer's display name.
    #[serde(default)]
    pub customer_name: String,
    /// The payment ID, prefixed pay_.
    #[serde(default)]
    pub id: String,
    /// When the customer paid, as an ISO 8601 timestamp.
    #[serde(default)]
    pub paid_at: String,
}

impl SuspensionAppealPayment {
    pub fn builder() -> SuspensionAppealPaymentBuilder {
        <SuspensionAppealPaymentBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct SuspensionAppealPaymentBuilder {
    account_name: Option<String>,
    customer_email: Option<String>,
    customer_name: Option<String>,
    id: Option<String>,
    paid_at: Option<String>,
}

impl SuspensionAppealPaymentBuilder {
    pub fn account_name(mut self, value: impl Into<String>) -> Self {
        self.account_name = Some(value.into());
        self
    }

    pub fn customer_email(mut self, value: impl Into<String>) -> Self {
        self.customer_email = Some(value.into());
        self
    }

    pub fn customer_name(mut self, value: impl Into<String>) -> Self {
        self.customer_name = Some(value.into());
        self
    }

    pub fn id(mut self, value: impl Into<String>) -> Self {
        self.id = Some(value.into());
        self
    }

    pub fn paid_at(mut self, value: impl Into<String>) -> Self {
        self.paid_at = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`SuspensionAppealPayment`].
    /// This method will fail if any of the following fields are not set:
    /// - [`account_name`](SuspensionAppealPaymentBuilder::account_name)
    /// - [`customer_email`](SuspensionAppealPaymentBuilder::customer_email)
    /// - [`customer_name`](SuspensionAppealPaymentBuilder::customer_name)
    /// - [`id`](SuspensionAppealPaymentBuilder::id)
    /// - [`paid_at`](SuspensionAppealPaymentBuilder::paid_at)
    pub fn build(self) -> Result<SuspensionAppealPayment, BuildError> {
        Ok(SuspensionAppealPayment {
            account_name: self
                .account_name
                .ok_or_else(|| BuildError::missing_field("account_name"))?,
            customer_email: self
                .customer_email
                .ok_or_else(|| BuildError::missing_field("customer_email"))?,
            customer_name: self
                .customer_name
                .ok_or_else(|| BuildError::missing_field("customer_name"))?,
            id: self.id.ok_or_else(|| BuildError::missing_field("id"))?,
            paid_at: self
                .paid_at
                .ok_or_else(|| BuildError::missing_field("paid_at"))?,
        })
    }
}
