pub use crate::prelude::*;

/// Settings for automatic refunds of Resolution Center cases. Fields you leave out keep their value. A threshold change while `locked` is `true` returns a `403`. You can send back the object from `GET` unchanged.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct UpdateAccountsRequestPaymentControlsResolutionCenterAutoRefund {
    /// Whop automatically refunds Resolution Center cases on card payments up to this amount in USD. Card payments include Visa, Mastercard, American Express and Discover. Send `null` or `0` to turn it off. Otherwise it must be at least `1`. Whop rounds it to cents.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub card_threshold_usd: Option<f64>,
    /// Whop automatically refunds Resolution Center cases on financing payments up to this amount in USD. Financing payments include Klarna, Affirm, Zip, Afterpay, Splitit and Sezzle. Send `null` or `0` to turn it off. Otherwise it must be at least `1`. Whop rounds it to cents.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub financing_threshold_usd: Option<f64>,
    /// Whether the thresholds are locked. You cannot change this field. Whop ignores it when you send it.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub locked: Option<bool>,
    /// Message the customer gets when Whop automatically refunds their case. A message is required while any threshold is set. You can also change it while `locked` is `true`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub message: Option<String>,
    /// Whop automatically refunds Resolution Center cases on PayPal and Venmo payments up to this amount in USD. Send `null` or `0` to turn it off. Otherwise it must be at least `1`. Whop rounds it to cents.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub paypal_threshold_usd: Option<f64>,
}

impl UpdateAccountsRequestPaymentControlsResolutionCenterAutoRefund {
    pub fn builder() -> UpdateAccountsRequestPaymentControlsResolutionCenterAutoRefundBuilder {
        <UpdateAccountsRequestPaymentControlsResolutionCenterAutoRefundBuilder as Default>::default(
        )
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct UpdateAccountsRequestPaymentControlsResolutionCenterAutoRefundBuilder {
    card_threshold_usd: Option<f64>,
    financing_threshold_usd: Option<f64>,
    locked: Option<bool>,
    message: Option<String>,
    paypal_threshold_usd: Option<f64>,
}

impl UpdateAccountsRequestPaymentControlsResolutionCenterAutoRefundBuilder {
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

    /// Consumes the builder and constructs a [`UpdateAccountsRequestPaymentControlsResolutionCenterAutoRefund`].
    pub fn build(
        self,
    ) -> Result<UpdateAccountsRequestPaymentControlsResolutionCenterAutoRefund, BuildError> {
        Ok(
            UpdateAccountsRequestPaymentControlsResolutionCenterAutoRefund {
                card_threshold_usd: self.card_threshold_usd,
                financing_threshold_usd: self.financing_threshold_usd,
                locked: self.locked,
                message: self.message,
                paypal_threshold_usd: self.paypal_threshold_usd,
            },
        )
    }
}
