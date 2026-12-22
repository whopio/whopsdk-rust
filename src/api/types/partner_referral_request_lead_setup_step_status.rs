pub use crate::prelude::*;

/// `incomplete` until Whop approves the step for the business. `completed` when Whop approved it and the partner is not credited for it. `activated` when Whop approved it and the partner helped with it.
#[non_exhaustive]
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum PartnerReferralRequestLeadSetupStepStatus {
    Incomplete,
    Completed,
    Activated,
    /// This variant is used for forward compatibility.
    /// If the server sends a value not recognized by the current SDK version,
    /// it will be captured here with the raw string value.
    __Unknown(String),
}
impl Serialize for PartnerReferralRequestLeadSetupStepStatus {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self {
            Self::Incomplete => serializer.serialize_str("incomplete"),
            Self::Completed => serializer.serialize_str("completed"),
            Self::Activated => serializer.serialize_str("activated"),
            Self::__Unknown(val) => serializer.serialize_str(val),
        }
    }
}

impl<'de> Deserialize<'de> for PartnerReferralRequestLeadSetupStepStatus {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let value = String::deserialize(deserializer)?;
        match value.as_str() {
            "incomplete" => Ok(Self::Incomplete),
            "completed" => Ok(Self::Completed),
            "activated" => Ok(Self::Activated),
            _ => Ok(Self::__Unknown(value)),
        }
    }
}

impl fmt::Display for PartnerReferralRequestLeadSetupStepStatus {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Incomplete => write!(f, "incomplete"),
            Self::Completed => write!(f, "completed"),
            Self::Activated => write!(f, "activated"),
            Self::__Unknown(val) => write!(f, "{}", val),
        }
    }
}
