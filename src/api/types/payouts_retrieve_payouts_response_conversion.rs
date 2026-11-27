pub use crate::prelude::*;

/// How the balance was converted into the payout currency before the payout was sent. `null` when the payout was sent from a balance in its own currency. Only returned to callers with payout:withdrawal:read on the owning ledger.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct RetrievePayoutsResponseConversion {
    /// The amount the conversion took from the balance, as a decimal string.
    #[serde(default)]
    pub from_amount: String,
    /// The currency of the balance the conversion took the amount from.
    #[serde(default)]
    pub from_currency: String,
    /// The conversion rate, in units of the payout currency for each unit of `from_currency`. Any conversion charge is included in this rate.
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers")]
    pub rate: f64,
}

impl RetrievePayoutsResponseConversion {
    pub fn builder() -> RetrievePayoutsResponseConversionBuilder {
        <RetrievePayoutsResponseConversionBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct RetrievePayoutsResponseConversionBuilder {
    from_amount: Option<String>,
    from_currency: Option<String>,
    rate: Option<f64>,
}

impl RetrievePayoutsResponseConversionBuilder {
    pub fn from_amount(mut self, value: impl Into<String>) -> Self {
        self.from_amount = Some(value.into());
        self
    }

    pub fn from_currency(mut self, value: impl Into<String>) -> Self {
        self.from_currency = Some(value.into());
        self
    }

    pub fn rate(mut self, value: f64) -> Self {
        self.rate = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`RetrievePayoutsResponseConversion`].
    /// This method will fail if any of the following fields are not set:
    /// - [`from_amount`](RetrievePayoutsResponseConversionBuilder::from_amount)
    /// - [`from_currency`](RetrievePayoutsResponseConversionBuilder::from_currency)
    /// - [`rate`](RetrievePayoutsResponseConversionBuilder::rate)
    pub fn build(self) -> Result<RetrievePayoutsResponseConversion, BuildError> {
        Ok(RetrievePayoutsResponseConversion {
            from_amount: self
                .from_amount
                .ok_or_else(|| BuildError::missing_field("from_amount"))?,
            from_currency: self
                .from_currency
                .ok_or_else(|| BuildError::missing_field("from_currency"))?,
            rate: self.rate.ok_or_else(|| BuildError::missing_field("rate"))?,
        })
    }
}
