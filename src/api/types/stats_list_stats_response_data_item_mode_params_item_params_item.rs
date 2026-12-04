pub use crate::prelude::*;

#[non_exhaustive]
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum ListStatsResponseDataItemModeParamsItemParamsItem {
    AccountId,
    AccountIds,
    UserId,
    /// This variant is used for forward compatibility.
    /// If the server sends a value not recognized by the current SDK version,
    /// it will be captured here with the raw string value.
    __Unknown(String),
}
impl Serialize for ListStatsResponseDataItemModeParamsItemParamsItem {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self {
            Self::AccountId => serializer.serialize_str("account_id"),
            Self::AccountIds => serializer.serialize_str("account_ids"),
            Self::UserId => serializer.serialize_str("user_id"),
            Self::__Unknown(val) => serializer.serialize_str(val),
        }
    }
}

impl<'de> Deserialize<'de> for ListStatsResponseDataItemModeParamsItemParamsItem {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let value = String::deserialize(deserializer)?;
        match value.as_str() {
            "account_id" => Ok(Self::AccountId),
            "account_ids" => Ok(Self::AccountIds),
            "user_id" => Ok(Self::UserId),
            _ => Ok(Self::__Unknown(value)),
        }
    }
}

impl fmt::Display for ListStatsResponseDataItemModeParamsItemParamsItem {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::AccountId => write!(f, "account_id"),
            Self::AccountIds => write!(f, "account_ids"),
            Self::UserId => write!(f, "user_id"),
            Self::__Unknown(val) => write!(f, "{}", val),
        }
    }
}
