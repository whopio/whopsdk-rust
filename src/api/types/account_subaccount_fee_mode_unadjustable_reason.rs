pub use crate::prelude::*;

/// Why the caller cannot change the mode, or `null` when `adjustable`. `requires_whop` means that only Whop can make the next change.
#[non_exhaustive]
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum AccountSubaccountFeeModeUnadjustableReason {
    NotPermitted,
    RequiresWhop,
    /// This variant is used for forward compatibility.
    /// If the server sends a value not recognized by the current SDK version,
    /// it will be captured here with the raw string value.
    __Unknown(String),
}
impl Serialize for AccountSubaccountFeeModeUnadjustableReason {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self {
            Self::NotPermitted => serializer.serialize_str("not_permitted"),
            Self::RequiresWhop => serializer.serialize_str("requires_whop"),
            Self::__Unknown(val) => serializer.serialize_str(val),
        }
    }
}

impl<'de> Deserialize<'de> for AccountSubaccountFeeModeUnadjustableReason {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let value = String::deserialize(deserializer)?;
        match value.as_str() {
            "not_permitted" => Ok(Self::NotPermitted),
            "requires_whop" => Ok(Self::RequiresWhop),
            _ => Ok(Self::__Unknown(value)),
        }
    }
}

impl fmt::Display for AccountSubaccountFeeModeUnadjustableReason {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NotPermitted => write!(f, "not_permitted"),
            Self::RequiresWhop => write!(f, "requires_whop"),
            Self::__Unknown(val) => write!(f, "{}", val),
        }
    }
}
