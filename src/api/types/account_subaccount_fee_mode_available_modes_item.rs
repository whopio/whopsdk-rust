pub use crate::prelude::*;

/// The modes the caller can change to through `PATCH`. Empty when `adjustable` is false.
#[non_exhaustive]
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum AccountSubaccountFeeModeAvailableModesItem {
    Inherit,
    SubaccountRates,
    SubaccountRatesCollectDifference,
    /// This variant is used for forward compatibility.
    /// If the server sends a value not recognized by the current SDK version,
    /// it will be captured here with the raw string value.
    __Unknown(String),
}
impl Serialize for AccountSubaccountFeeModeAvailableModesItem {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self {
            Self::Inherit => serializer.serialize_str("inherit"),
            Self::SubaccountRates => serializer.serialize_str("subaccount_rates"),
            Self::SubaccountRatesCollectDifference => {
                serializer.serialize_str("subaccount_rates_collect_difference")
            }
            Self::__Unknown(val) => serializer.serialize_str(val),
        }
    }
}

impl<'de> Deserialize<'de> for AccountSubaccountFeeModeAvailableModesItem {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let value = String::deserialize(deserializer)?;
        match value.as_str() {
            "inherit" => Ok(Self::Inherit),
            "subaccount_rates" => Ok(Self::SubaccountRates),
            "subaccount_rates_collect_difference" => Ok(Self::SubaccountRatesCollectDifference),
            _ => Ok(Self::__Unknown(value)),
        }
    }
}

impl fmt::Display for AccountSubaccountFeeModeAvailableModesItem {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Inherit => write!(f, "inherit"),
            Self::SubaccountRates => write!(f, "subaccount_rates"),
            Self::SubaccountRatesCollectDifference => {
                write!(f, "subaccount_rates_collect_difference")
            }
            Self::__Unknown(val) => write!(f, "{}", val),
        }
    }
}
