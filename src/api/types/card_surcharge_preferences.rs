pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct CardSurchargePreferences {
    /// Whether credit card payments with `apply_surcharge` add the surcharge. False when the account cannot surcharge, even if it was turned on.
    #[serde(default)]
    pub enabled: bool,
    /// The highest percentage this account can set. It is 3, or lower where the business's state sets a lower limit. Null when the account cannot surcharge, such as a business outside the US or in a state that does not allow surcharges.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers::option")]
    pub maximum_percentage: Option<f64>,
    /// The surcharge as a percentage of the purchase after discounts and before tax, such as `3` for 3%. Null while the surcharge is off.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers::option")]
    pub percentage: Option<f64>,
}

impl CardSurchargePreferences {
    pub fn builder() -> CardSurchargePreferencesBuilder {
        <CardSurchargePreferencesBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct CardSurchargePreferencesBuilder {
    enabled: Option<bool>,
    maximum_percentage: Option<f64>,
    percentage: Option<f64>,
}

impl CardSurchargePreferencesBuilder {
    pub fn enabled(mut self, value: bool) -> Self {
        self.enabled = Some(value);
        self
    }

    pub fn maximum_percentage(mut self, value: f64) -> Self {
        self.maximum_percentage = Some(value);
        self
    }

    pub fn percentage(mut self, value: f64) -> Self {
        self.percentage = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`CardSurchargePreferences`].
    /// This method will fail if any of the following fields are not set:
    /// - [`enabled`](CardSurchargePreferencesBuilder::enabled)
    pub fn build(self) -> Result<CardSurchargePreferences, BuildError> {
        Ok(CardSurchargePreferences {
            enabled: self
                .enabled
                .ok_or_else(|| BuildError::missing_field("enabled"))?,
            maximum_percentage: self.maximum_percentage,
            percentage: self.percentage,
        })
    }
}
