pub use crate::prelude::*;

/// Who is responsible for payment-related negative balances on this subaccount. `platform`: the platform is liable when this subaccount can't pay back negative balances resulting from payments, and holds them as a reserve. `whop`: Whop is liable when this subaccount can't pay back negative balances resulting from payments. The platform sets it when it creates the subaccount, and after that only Whop can change it. Null for an account that isn't a subaccount.
#[non_exhaustive]
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum AccountNegativeBalanceLiability {
    Whop,
    Platform,
    /// This variant is used for forward compatibility.
    /// If the server sends a value not recognized by the current SDK version,
    /// it will be captured here with the raw string value.
    __Unknown(String),
}
impl Serialize for AccountNegativeBalanceLiability {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self {
            Self::Whop => serializer.serialize_str("whop"),
            Self::Platform => serializer.serialize_str("platform"),
            Self::__Unknown(val) => serializer.serialize_str(val),
        }
    }
}

impl<'de> Deserialize<'de> for AccountNegativeBalanceLiability {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let value = String::deserialize(deserializer)?;
        match value.as_str() {
            "whop" => Ok(Self::Whop),
            "platform" => Ok(Self::Platform),
            _ => Ok(Self::__Unknown(value)),
        }
    }
}

impl fmt::Display for AccountNegativeBalanceLiability {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Whop => write!(f, "whop"),
            Self::Platform => write!(f, "platform"),
            Self::__Unknown(val) => write!(f, "{}", val),
        }
    }
}
