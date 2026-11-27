pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(tag = "type")]
#[non_exhaustive]
pub enum PaymentRegisterDiscount {
    #[serde(rename = "flat_amount")]
    #[non_exhaustive]
    FlatAmount {
        amount_off: PaymentRegisterDiscountFlatAmountAmountOff,
    },

    #[serde(rename = "percentage")]
    #[non_exhaustive]
    Percentage {
        #[serde(default)]
        #[serde(with = "crate::core::number_serializers")]
        percentage: f64,
    },

    /// Catch-all variant for unrecognized discriminant values.
    /// If the server sends a discriminant not recognized by the current SDK
    /// version, the raw payload is captured here so callers can still inspect it.
    #[serde(untagged)]
    __Unknown(serde_json::Value),
}

impl PaymentRegisterDiscount {
    pub fn flat_amount(amount_off: PaymentRegisterDiscountFlatAmountAmountOff) -> Self {
        Self::FlatAmount { amount_off }
    }

    pub fn percentage(percentage: f64) -> Self {
        Self::Percentage { percentage }
    }

    pub fn unknown(value: serde_json::Value) -> Self {
        Self::__Unknown(value)
    }
}
