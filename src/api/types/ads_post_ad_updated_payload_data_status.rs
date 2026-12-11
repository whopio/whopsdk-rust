pub use crate::prelude::*;

/// Whether the ad is enabled. `active` and `paused` are set by you. `in_review` and `rejected` come from ad review. An ad that another user adds to the campaign starts as `pending_approval`. It becomes `active` when the business approves it. It becomes `declined` when the business declines it.
#[non_exhaustive]
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum PostAdUpdatedPayloadDataStatus {
    Active,
    Paused,
    InReview,
    Rejected,
    PendingApproval,
    Declined,
    /// This variant is used for forward compatibility.
    /// If the server sends a value not recognized by the current SDK version,
    /// it will be captured here with the raw string value.
    __Unknown(String),
}
impl Serialize for PostAdUpdatedPayloadDataStatus {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self {
            Self::Active => serializer.serialize_str("active"),
            Self::Paused => serializer.serialize_str("paused"),
            Self::InReview => serializer.serialize_str("in_review"),
            Self::Rejected => serializer.serialize_str("rejected"),
            Self::PendingApproval => serializer.serialize_str("pending_approval"),
            Self::Declined => serializer.serialize_str("declined"),
            Self::__Unknown(val) => serializer.serialize_str(val),
        }
    }
}

impl<'de> Deserialize<'de> for PostAdUpdatedPayloadDataStatus {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let value = String::deserialize(deserializer)?;
        match value.as_str() {
            "active" => Ok(Self::Active),
            "paused" => Ok(Self::Paused),
            "in_review" => Ok(Self::InReview),
            "rejected" => Ok(Self::Rejected),
            "pending_approval" => Ok(Self::PendingApproval),
            "declined" => Ok(Self::Declined),
            _ => Ok(Self::__Unknown(value)),
        }
    }
}

impl fmt::Display for PostAdUpdatedPayloadDataStatus {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Active => write!(f, "active"),
            Self::Paused => write!(f, "paused"),
            Self::InReview => write!(f, "in_review"),
            Self::Rejected => write!(f, "rejected"),
            Self::PendingApproval => write!(f, "pending_approval"),
            Self::Declined => write!(f, "declined"),
            Self::__Unknown(val) => write!(f, "{}", val),
        }
    }
}
