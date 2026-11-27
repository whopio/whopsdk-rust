pub use crate::prelude::*;

/// The delivery status for this email.
#[non_exhaustive]
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum ExternalMessageEmailStatus {
    Received,
    Spam,
    Virus,
    Queued,
    Sent,
    Delivered,
    Bounced,
    Complained,
    Failed,
    RefusedUnsubscribed,
    RefusedRateLimited,
    RefusedSpam,
    Delayed,
    /// This variant is used for forward compatibility.
    /// If the server sends a value not recognized by the current SDK version,
    /// it will be captured here with the raw string value.
    __Unknown(String),
}
impl Serialize for ExternalMessageEmailStatus {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self {
            Self::Received => serializer.serialize_str("received"),
            Self::Spam => serializer.serialize_str("spam"),
            Self::Virus => serializer.serialize_str("virus"),
            Self::Queued => serializer.serialize_str("queued"),
            Self::Sent => serializer.serialize_str("sent"),
            Self::Delivered => serializer.serialize_str("delivered"),
            Self::Bounced => serializer.serialize_str("bounced"),
            Self::Complained => serializer.serialize_str("complained"),
            Self::Failed => serializer.serialize_str("failed"),
            Self::RefusedUnsubscribed => serializer.serialize_str("refused_unsubscribed"),
            Self::RefusedRateLimited => serializer.serialize_str("refused_rate_limited"),
            Self::RefusedSpam => serializer.serialize_str("refused_spam"),
            Self::Delayed => serializer.serialize_str("delayed"),
            Self::__Unknown(val) => serializer.serialize_str(val),
        }
    }
}

impl<'de> Deserialize<'de> for ExternalMessageEmailStatus {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let value = String::deserialize(deserializer)?;
        match value.as_str() {
            "received" => Ok(Self::Received),
            "spam" => Ok(Self::Spam),
            "virus" => Ok(Self::Virus),
            "queued" => Ok(Self::Queued),
            "sent" => Ok(Self::Sent),
            "delivered" => Ok(Self::Delivered),
            "bounced" => Ok(Self::Bounced),
            "complained" => Ok(Self::Complained),
            "failed" => Ok(Self::Failed),
            "refused_unsubscribed" => Ok(Self::RefusedUnsubscribed),
            "refused_rate_limited" => Ok(Self::RefusedRateLimited),
            "refused_spam" => Ok(Self::RefusedSpam),
            "delayed" => Ok(Self::Delayed),
            _ => Ok(Self::__Unknown(value)),
        }
    }
}

impl fmt::Display for ExternalMessageEmailStatus {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Received => write!(f, "received"),
            Self::Spam => write!(f, "spam"),
            Self::Virus => write!(f, "virus"),
            Self::Queued => write!(f, "queued"),
            Self::Sent => write!(f, "sent"),
            Self::Delivered => write!(f, "delivered"),
            Self::Bounced => write!(f, "bounced"),
            Self::Complained => write!(f, "complained"),
            Self::Failed => write!(f, "failed"),
            Self::RefusedUnsubscribed => write!(f, "refused_unsubscribed"),
            Self::RefusedRateLimited => write!(f, "refused_rate_limited"),
            Self::RefusedSpam => write!(f, "refused_spam"),
            Self::Delayed => write!(f, "delayed"),
            Self::__Unknown(val) => write!(f, "{}", val),
        }
    }
}
