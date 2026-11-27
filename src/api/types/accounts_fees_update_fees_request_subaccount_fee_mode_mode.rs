pub use crate::prelude::*;

/// How this account charges its subaccounts. `inherit` charges subaccounts this account's rates. `subaccount_rates` charges subaccounts their own rates. `subaccount_rates_collect_difference` charges subaccounts their own rates. With `subaccount_rates_collect_difference`, this account receives the amount above its own rate.
#[non_exhaustive]
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum UpdateFeesRequestSubaccountFeeModeMode {
    Inherit,
    SubaccountRates,
    SubaccountRatesCollectDifference,
    /// This variant is used for forward compatibility.
    /// If the server sends a value not recognized by the current SDK version,
    /// it will be captured here with the raw string value.
    __Unknown(String),
}
impl Serialize for UpdateFeesRequestSubaccountFeeModeMode {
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

impl<'de> Deserialize<'de> for UpdateFeesRequestSubaccountFeeModeMode {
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

impl fmt::Display for UpdateFeesRequestSubaccountFeeModeMode {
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
