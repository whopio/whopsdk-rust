pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct PaymentLevelsRebateEstimate {
    /// Estimated part of the account's monthly rebate for this payment, in the currency it settled in. `0` when the account's spend so far doesn't cover it, or its fee is already at or below the level's rate.
    #[serde(default)]
    pub amount: Money,
    /// How much of the payment the account's spend so far covers, from `0` to `1`. The month's earliest card payments are covered first.
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers")]
    pub covered_share: f64,
    /// Processing fee as a percentage of the amount it was charged on, before the rebate, where `2.7` means 2.7%.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers::option")]
    pub effective_rate_percentage: Option<f64>,
    /// The account's level so far this month, from `0` up to `10`. The month closes at the highest level the account reaches.
    #[serde(default)]
    pub level: i64,
    /// Card processing percentage at `level` for cards from `region`, where `2.1` means 2.1%. `null` when the fee matched no level rate.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers::option")]
    pub processing_rate_percentage: Option<f64>,
    /// Card region the processing fee was charged in, which sets `processing_rate_percentage`. `null` when the fee matched no level rate.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub region: Option<PaymentLevelsRebateEstimateRegion>,
}

impl PaymentLevelsRebateEstimate {
    pub fn builder() -> PaymentLevelsRebateEstimateBuilder {
        <PaymentLevelsRebateEstimateBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct PaymentLevelsRebateEstimateBuilder {
    amount: Option<Money>,
    covered_share: Option<f64>,
    effective_rate_percentage: Option<f64>,
    level: Option<i64>,
    processing_rate_percentage: Option<f64>,
    region: Option<PaymentLevelsRebateEstimateRegion>,
}

impl PaymentLevelsRebateEstimateBuilder {
    pub fn amount(mut self, value: Money) -> Self {
        self.amount = Some(value);
        self
    }

    pub fn covered_share(mut self, value: f64) -> Self {
        self.covered_share = Some(value);
        self
    }

    pub fn effective_rate_percentage(mut self, value: f64) -> Self {
        self.effective_rate_percentage = Some(value);
        self
    }

    pub fn level(mut self, value: i64) -> Self {
        self.level = Some(value);
        self
    }

    pub fn processing_rate_percentage(mut self, value: f64) -> Self {
        self.processing_rate_percentage = Some(value);
        self
    }

    pub fn region(mut self, value: PaymentLevelsRebateEstimateRegion) -> Self {
        self.region = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`PaymentLevelsRebateEstimate`].
    /// This method will fail if any of the following fields are not set:
    /// - [`amount`](PaymentLevelsRebateEstimateBuilder::amount)
    /// - [`covered_share`](PaymentLevelsRebateEstimateBuilder::covered_share)
    /// - [`level`](PaymentLevelsRebateEstimateBuilder::level)
    pub fn build(self) -> Result<PaymentLevelsRebateEstimate, BuildError> {
        Ok(PaymentLevelsRebateEstimate {
            amount: self
                .amount
                .ok_or_else(|| BuildError::missing_field("amount"))?,
            covered_share: self
                .covered_share
                .ok_or_else(|| BuildError::missing_field("covered_share"))?,
            effective_rate_percentage: self.effective_rate_percentage,
            level: self
                .level
                .ok_or_else(|| BuildError::missing_field("level"))?,
            processing_rate_percentage: self.processing_rate_percentage,
            region: self.region,
        })
    }
}
