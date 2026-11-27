pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct AccountResolutionCenterAutoRefundControl {
    /// Whop automatically refunds Resolution Center cases on card payments up to this amount in USD. Card payments include Visa, Mastercard, American Express and Discover. `null` when Whop does not automatically refund card cases. You can change it with `PATCH /accounts/{id}` while `locked` is `false`.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers::option")]
    pub card_threshold_usd: Option<f64>,
    /// Whop automatically refunds Resolution Center cases on financing payments up to this amount in USD. Financing payments include Klarna, Affirm, Zip, Afterpay, Splitit and Sezzle. `null` when Whop does not automatically refund financing cases. You can change it with `PATCH /accounts/{id}` while `locked` is `false`.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers::option")]
    pub financing_threshold_usd: Option<f64>,
    /// Whether the thresholds are locked. While `true`, `PATCH /accounts/{id}` refuses a threshold change with a `403`. You cannot change this field.
    #[serde(default)]
    pub locked: bool,
    /// Message the customer gets when Whop automatically refunds their case. `null` when no message is set. You can change it with `PATCH /accounts/{id}`. You can also change it while `locked` is `true`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub message: Option<String>,
    /// Whop automatically refunds Resolution Center cases on PayPal and Venmo payments up to this amount in USD. `null` when Whop does not automatically refund these cases. You can change it with `PATCH /accounts/{id}` while `locked` is `false`.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers::option")]
    pub paypal_threshold_usd: Option<f64>,
}

impl AccountResolutionCenterAutoRefundControl {
    pub fn builder() -> AccountResolutionCenterAutoRefundControlBuilder {
        <AccountResolutionCenterAutoRefundControlBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct AccountResolutionCenterAutoRefundControlBuilder {
    card_threshold_usd: Option<f64>,
    financing_threshold_usd: Option<f64>,
    locked: Option<bool>,
    message: Option<String>,
    paypal_threshold_usd: Option<f64>,
}

impl AccountResolutionCenterAutoRefundControlBuilder {
    pub fn card_threshold_usd(mut self, value: f64) -> Self {
        self.card_threshold_usd = Some(value);
        self
    }

    pub fn financing_threshold_usd(mut self, value: f64) -> Self {
        self.financing_threshold_usd = Some(value);
        self
    }

    pub fn locked(mut self, value: bool) -> Self {
        self.locked = Some(value);
        self
    }

    pub fn message(mut self, value: impl Into<String>) -> Self {
        self.message = Some(value.into());
        self
    }

    pub fn paypal_threshold_usd(mut self, value: f64) -> Self {
        self.paypal_threshold_usd = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`AccountResolutionCenterAutoRefundControl`].
    /// This method will fail if any of the following fields are not set:
    /// - [`locked`](AccountResolutionCenterAutoRefundControlBuilder::locked)
    pub fn build(self) -> Result<AccountResolutionCenterAutoRefundControl, BuildError> {
        Ok(AccountResolutionCenterAutoRefundControl {
            card_threshold_usd: self.card_threshold_usd,
            financing_threshold_usd: self.financing_threshold_usd,
            locked: self
                .locked
                .ok_or_else(|| BuildError::missing_field("locked"))?,
            message: self.message,
            paypal_threshold_usd: self.paypal_threshold_usd,
        })
    }
}
