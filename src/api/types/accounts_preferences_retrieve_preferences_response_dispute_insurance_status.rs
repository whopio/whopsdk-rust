pub use crate::prelude::*;

/// Where the account's dispute insurance stands. `inactive`: the account is not enrolled. `training`: the account is enrolled and the insurer is learning its payments, so no dispute is covered yet. `active`: fraud disputes on payments the insurer approved are covered. Set it to `training` to enroll the account and accept the dispute insurance fee on each payment. Whop then sends the account's card payments to an insurer for fraud review. It cannot be set back, and only Whop moves it to `active`. `null` when dispute insurance is not available to the account.
#[non_exhaustive]
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum RetrievePreferencesResponseDisputeInsuranceStatus {
    Inactive,
    Training,
    Active,
    /// This variant is used for forward compatibility.
    /// If the server sends a value not recognized by the current SDK version,
    /// it will be captured here with the raw string value.
    __Unknown(String),
}
impl Serialize for RetrievePreferencesResponseDisputeInsuranceStatus {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self {
            Self::Inactive => serializer.serialize_str("inactive"),
            Self::Training => serializer.serialize_str("training"),
            Self::Active => serializer.serialize_str("active"),
            Self::__Unknown(val) => serializer.serialize_str(val),
        }
    }
}

impl<'de> Deserialize<'de> for RetrievePreferencesResponseDisputeInsuranceStatus {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let value = String::deserialize(deserializer)?;
        match value.as_str() {
            "inactive" => Ok(Self::Inactive),
            "training" => Ok(Self::Training),
            "active" => Ok(Self::Active),
            _ => Ok(Self::__Unknown(value)),
        }
    }
}

impl fmt::Display for RetrievePreferencesResponseDisputeInsuranceStatus {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Inactive => write!(f, "inactive"),
            Self::Training => write!(f, "training"),
            Self::Active => write!(f, "active"),
            Self::__Unknown(val) => write!(f, "{}", val),
        }
    }
}
