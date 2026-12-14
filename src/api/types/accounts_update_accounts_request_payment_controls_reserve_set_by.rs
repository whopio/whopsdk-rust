pub use crate::prelude::*;

/// `platform` to set the reserve yourself. `whop` to let Whop set it again. With `whop`, Whop ignores `percentage` and `hold_period_days`.
#[non_exhaustive]
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum UpdateAccountsRequestPaymentControlsReserveSetBy {
    Whop,
    Platform,
    /// This variant is used for forward compatibility.
    /// If the server sends a value not recognized by the current SDK version,
    /// it will be captured here with the raw string value.
    __Unknown(String),
}
impl Serialize for UpdateAccountsRequestPaymentControlsReserveSetBy {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self {
            Self::Whop => serializer.serialize_str("whop"),
            Self::Platform => serializer.serialize_str("platform"),
            Self::__Unknown(val) => serializer.serialize_str(val),
        }
    }
}

impl<'de> Deserialize<'de> for UpdateAccountsRequestPaymentControlsReserveSetBy {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let value = String::deserialize(deserializer)?;
        match value.as_str() {
            "whop" => Ok(Self::Whop),
            "platform" => Ok(Self::Platform),
            _ => Ok(Self::__Unknown(value)),
        }
    }
}

impl fmt::Display for UpdateAccountsRequestPaymentControlsReserveSetBy {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Whop => write!(f, "whop"),
            Self::Platform => write!(f, "platform"),
            Self::__Unknown(val) => write!(f, "{}", val),
        }
    }
}
