pub use crate::prelude::*;

/// Why the account banned this member. `null` when `banned_at` is `null`.
#[non_exhaustive]
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum MemberBanReason {
    Spamming,
    Harassment,
    BottingContentRewards,
    BottingNegativeReviews,
    Other,
    ControlCenterBlockedCountry,
    /// This variant is used for forward compatibility.
    /// If the server sends a value not recognized by the current SDK version,
    /// it will be captured here with the raw string value.
    __Unknown(String),
}
impl Serialize for MemberBanReason {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self {
            Self::Spamming => serializer.serialize_str("spamming"),
            Self::Harassment => serializer.serialize_str("harassment"),
            Self::BottingContentRewards => serializer.serialize_str("botting_content_rewards"),
            Self::BottingNegativeReviews => serializer.serialize_str("botting_negative_reviews"),
            Self::Other => serializer.serialize_str("other"),
            Self::ControlCenterBlockedCountry => {
                serializer.serialize_str("control_center_blocked_country")
            }
            Self::__Unknown(val) => serializer.serialize_str(val),
        }
    }
}

impl<'de> Deserialize<'de> for MemberBanReason {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let value = String::deserialize(deserializer)?;
        match value.as_str() {
            "spamming" => Ok(Self::Spamming),
            "harassment" => Ok(Self::Harassment),
            "botting_content_rewards" => Ok(Self::BottingContentRewards),
            "botting_negative_reviews" => Ok(Self::BottingNegativeReviews),
            "other" => Ok(Self::Other),
            "control_center_blocked_country" => Ok(Self::ControlCenterBlockedCountry),
            _ => Ok(Self::__Unknown(value)),
        }
    }
}

impl fmt::Display for MemberBanReason {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Spamming => write!(f, "spamming"),
            Self::Harassment => write!(f, "harassment"),
            Self::BottingContentRewards => write!(f, "botting_content_rewards"),
            Self::BottingNegativeReviews => write!(f, "botting_negative_reviews"),
            Self::Other => write!(f, "other"),
            Self::ControlCenterBlockedCountry => write!(f, "control_center_blocked_country"),
            Self::__Unknown(val) => write!(f, "{}", val),
        }
    }
}
