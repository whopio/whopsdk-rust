pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct PaymentRuleCheckShare {
    /// How many payments in this sample had a result for this check. At most 1,000.
    #[serde(default)]
    pub count: i64,
    /// How many of those payments had a Not available result.
    #[serde(default)]
    pub unavailable_count: i64,
    /// The fraction of this sample whose bank result is Not available. A number from 0 to 1. `null` when `count` is under 50.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers::option")]
    pub unavailable_share: Option<f64>,
}

impl PaymentRuleCheckShare {
    pub fn builder() -> PaymentRuleCheckShareBuilder {
        <PaymentRuleCheckShareBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct PaymentRuleCheckShareBuilder {
    count: Option<i64>,
    unavailable_count: Option<i64>,
    unavailable_share: Option<f64>,
}

impl PaymentRuleCheckShareBuilder {
    pub fn count(mut self, value: i64) -> Self {
        self.count = Some(value);
        self
    }

    pub fn unavailable_count(mut self, value: i64) -> Self {
        self.unavailable_count = Some(value);
        self
    }

    pub fn unavailable_share(mut self, value: f64) -> Self {
        self.unavailable_share = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`PaymentRuleCheckShare`].
    /// This method will fail if any of the following fields are not set:
    /// - [`count`](PaymentRuleCheckShareBuilder::count)
    /// - [`unavailable_count`](PaymentRuleCheckShareBuilder::unavailable_count)
    pub fn build(self) -> Result<PaymentRuleCheckShare, BuildError> {
        Ok(PaymentRuleCheckShare {
            count: self
                .count
                .ok_or_else(|| BuildError::missing_field("count"))?,
            unavailable_count: self
                .unavailable_count
                .ok_or_else(|| BuildError::missing_field("unavailable_count"))?,
            unavailable_share: self.unavailable_share,
        })
    }
}
