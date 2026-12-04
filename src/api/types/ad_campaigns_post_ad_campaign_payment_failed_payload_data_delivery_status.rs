pub use crate::prelude::*;

/// Whether the campaign's ads are delivering right now, and if not, why. Content review is in_review; a campaign waiting to start is processing. Account billing failures set payment_failed without changing the configured status. Successful payment retry clears that block and recalculates delivery. When several states apply at once, the highest-precedence one is returned.
#[non_exhaustive]
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum PostAdCampaignPaymentFailedPayloadDataDeliveryStatus {
    PaymentFailed,
    Rejected,
    Draft,
    Paused,
    InReview,
    Learning,
    Processing,
    ReviseContent,
    Issues,
    Scheduled,
    Completed,
    OffSchedule,
    Active,
    /// This variant is used for forward compatibility.
    /// If the server sends a value not recognized by the current SDK version,
    /// it will be captured here with the raw string value.
    __Unknown(String),
}
impl Serialize for PostAdCampaignPaymentFailedPayloadDataDeliveryStatus {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self {
            Self::PaymentFailed => serializer.serialize_str("payment_failed"),
            Self::Rejected => serializer.serialize_str("rejected"),
            Self::Draft => serializer.serialize_str("draft"),
            Self::Paused => serializer.serialize_str("paused"),
            Self::InReview => serializer.serialize_str("in_review"),
            Self::Learning => serializer.serialize_str("learning"),
            Self::Processing => serializer.serialize_str("processing"),
            Self::ReviseContent => serializer.serialize_str("revise_content"),
            Self::Issues => serializer.serialize_str("issues"),
            Self::Scheduled => serializer.serialize_str("scheduled"),
            Self::Completed => serializer.serialize_str("completed"),
            Self::OffSchedule => serializer.serialize_str("off_schedule"),
            Self::Active => serializer.serialize_str("active"),
            Self::__Unknown(val) => serializer.serialize_str(val),
        }
    }
}

impl<'de> Deserialize<'de> for PostAdCampaignPaymentFailedPayloadDataDeliveryStatus {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let value = String::deserialize(deserializer)?;
        match value.as_str() {
            "payment_failed" => Ok(Self::PaymentFailed),
            "rejected" => Ok(Self::Rejected),
            "draft" => Ok(Self::Draft),
            "paused" => Ok(Self::Paused),
            "in_review" => Ok(Self::InReview),
            "learning" => Ok(Self::Learning),
            "processing" => Ok(Self::Processing),
            "revise_content" => Ok(Self::ReviseContent),
            "issues" => Ok(Self::Issues),
            "scheduled" => Ok(Self::Scheduled),
            "completed" => Ok(Self::Completed),
            "off_schedule" => Ok(Self::OffSchedule),
            "active" => Ok(Self::Active),
            _ => Ok(Self::__Unknown(value)),
        }
    }
}

impl fmt::Display for PostAdCampaignPaymentFailedPayloadDataDeliveryStatus {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::PaymentFailed => write!(f, "payment_failed"),
            Self::Rejected => write!(f, "rejected"),
            Self::Draft => write!(f, "draft"),
            Self::Paused => write!(f, "paused"),
            Self::InReview => write!(f, "in_review"),
            Self::Learning => write!(f, "learning"),
            Self::Processing => write!(f, "processing"),
            Self::ReviseContent => write!(f, "revise_content"),
            Self::Issues => write!(f, "issues"),
            Self::Scheduled => write!(f, "scheduled"),
            Self::Completed => write!(f, "completed"),
            Self::OffSchedule => write!(f, "off_schedule"),
            Self::Active => write!(f, "active"),
            Self::__Unknown(val) => write!(f, "{}", val),
        }
    }
}
