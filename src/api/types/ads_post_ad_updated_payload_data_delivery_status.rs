pub use crate::prelude::*;

/// Whether the ad is delivering right now, and if not, why. When several states apply at once, the highest-precedence one is returned.
#[non_exhaustive]
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum PostAdUpdatedPayloadDataDeliveryStatus {
    Rejected,
    InReview,
    Draft,
    Paused,
    Processing,
    ReviseContent,
    Issues,
    Scheduled,
    Completed,
    OffSchedule,
    Learning,
    Active,
    PendingApproval,
    Declined,
    /// This variant is used for forward compatibility.
    /// If the server sends a value not recognized by the current SDK version,
    /// it will be captured here with the raw string value.
    __Unknown(String),
}
impl Serialize for PostAdUpdatedPayloadDataDeliveryStatus {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self {
            Self::Rejected => serializer.serialize_str("rejected"),
            Self::InReview => serializer.serialize_str("in_review"),
            Self::Draft => serializer.serialize_str("draft"),
            Self::Paused => serializer.serialize_str("paused"),
            Self::Processing => serializer.serialize_str("processing"),
            Self::ReviseContent => serializer.serialize_str("revise_content"),
            Self::Issues => serializer.serialize_str("issues"),
            Self::Scheduled => serializer.serialize_str("scheduled"),
            Self::Completed => serializer.serialize_str("completed"),
            Self::OffSchedule => serializer.serialize_str("off_schedule"),
            Self::Learning => serializer.serialize_str("learning"),
            Self::Active => serializer.serialize_str("active"),
            Self::PendingApproval => serializer.serialize_str("pending_approval"),
            Self::Declined => serializer.serialize_str("declined"),
            Self::__Unknown(val) => serializer.serialize_str(val),
        }
    }
}

impl<'de> Deserialize<'de> for PostAdUpdatedPayloadDataDeliveryStatus {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let value = String::deserialize(deserializer)?;
        match value.as_str() {
            "rejected" => Ok(Self::Rejected),
            "in_review" => Ok(Self::InReview),
            "draft" => Ok(Self::Draft),
            "paused" => Ok(Self::Paused),
            "processing" => Ok(Self::Processing),
            "revise_content" => Ok(Self::ReviseContent),
            "issues" => Ok(Self::Issues),
            "scheduled" => Ok(Self::Scheduled),
            "completed" => Ok(Self::Completed),
            "off_schedule" => Ok(Self::OffSchedule),
            "learning" => Ok(Self::Learning),
            "active" => Ok(Self::Active),
            "pending_approval" => Ok(Self::PendingApproval),
            "declined" => Ok(Self::Declined),
            _ => Ok(Self::__Unknown(value)),
        }
    }
}

impl fmt::Display for PostAdUpdatedPayloadDataDeliveryStatus {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Rejected => write!(f, "rejected"),
            Self::InReview => write!(f, "in_review"),
            Self::Draft => write!(f, "draft"),
            Self::Paused => write!(f, "paused"),
            Self::Processing => write!(f, "processing"),
            Self::ReviseContent => write!(f, "revise_content"),
            Self::Issues => write!(f, "issues"),
            Self::Scheduled => write!(f, "scheduled"),
            Self::Completed => write!(f, "completed"),
            Self::OffSchedule => write!(f, "off_schedule"),
            Self::Learning => write!(f, "learning"),
            Self::Active => write!(f, "active"),
            Self::PendingApproval => write!(f, "pending_approval"),
            Self::Declined => write!(f, "declined"),
            Self::__Unknown(val) => write!(f, "{}", val),
        }
    }
}
