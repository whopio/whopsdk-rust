pub use crate::prelude::*;

/// The card surcharge a point of sale adds to credit card payments, replaced as a whole. You can always turn it off. You can turn it on only when `card_surcharge.maximum_percentage` is not null. Requires the `company:update` scope on your API key.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct UpdatePreferencesRequestCardSurcharge {
    /// Whether credit card payments with `apply_surcharge` add the surcharge.
    #[serde(default)]
    pub enabled: bool,
    /// The surcharge as a percentage, such as `3` for 3%. Greater than 0, with at most 2 decimal places, and at most `maximum_percentage`. Required when `enabled` is true. Turning the surcharge off clears it.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub percentage: Option<f64>,
}

impl UpdatePreferencesRequestCardSurcharge {
    pub fn builder() -> UpdatePreferencesRequestCardSurchargeBuilder {
        <UpdatePreferencesRequestCardSurchargeBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct UpdatePreferencesRequestCardSurchargeBuilder {
    enabled: Option<bool>,
    percentage: Option<f64>,
}

impl UpdatePreferencesRequestCardSurchargeBuilder {
    pub fn enabled(mut self, value: bool) -> Self {
        self.enabled = Some(value);
        self
    }

    pub fn percentage(mut self, value: f64) -> Self {
        self.percentage = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`UpdatePreferencesRequestCardSurcharge`].
    /// This method will fail if any of the following fields are not set:
    /// - [`enabled`](UpdatePreferencesRequestCardSurchargeBuilder::enabled)
    pub fn build(self) -> Result<UpdatePreferencesRequestCardSurcharge, BuildError> {
        Ok(UpdatePreferencesRequestCardSurcharge {
            enabled: self
                .enabled
                .ok_or_else(|| BuildError::missing_field("enabled"))?,
            percentage: self.percentage,
        })
    }
}
