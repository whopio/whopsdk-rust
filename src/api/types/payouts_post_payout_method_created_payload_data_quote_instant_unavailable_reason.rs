pub use crate::prelude::*;

/// Why instant delivery is unavailable. `new_payout_method_hold` means the payout method is within its initial instant delivery hold. `minimum_crypto_sales_not_met` means the account has not reached the sales requirement for instant cryptocurrency payouts. `null` means neither restriction applies.
#[non_exhaustive]
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum PostPayoutMethodCreatedPayloadDataQuoteInstantUnavailableReason {
    MinimumCryptoSalesNotMet,
    NewPayoutMethodHold,
    /// This variant is used for forward compatibility.
    /// If the server sends a value not recognized by the current SDK version,
    /// it will be captured here with the raw string value.
    __Unknown(String),
}
impl Serialize for PostPayoutMethodCreatedPayloadDataQuoteInstantUnavailableReason {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self {
            Self::MinimumCryptoSalesNotMet => {
                serializer.serialize_str("minimum_crypto_sales_not_met")
            }
            Self::NewPayoutMethodHold => serializer.serialize_str("new_payout_method_hold"),
            Self::__Unknown(val) => serializer.serialize_str(val),
        }
    }
}

impl<'de> Deserialize<'de> for PostPayoutMethodCreatedPayloadDataQuoteInstantUnavailableReason {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let value = String::deserialize(deserializer)?;
        match value.as_str() {
            "minimum_crypto_sales_not_met" => Ok(Self::MinimumCryptoSalesNotMet),
            "new_payout_method_hold" => Ok(Self::NewPayoutMethodHold),
            _ => Ok(Self::__Unknown(value)),
        }
    }
}

impl fmt::Display for PostPayoutMethodCreatedPayloadDataQuoteInstantUnavailableReason {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::MinimumCryptoSalesNotMet => write!(f, "minimum_crypto_sales_not_met"),
            Self::NewPayoutMethodHold => write!(f, "new_payout_method_hold"),
            Self::__Unknown(val) => write!(f, "{}", val),
        }
    }
}
