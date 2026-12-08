pub use crate::prelude::*;

/// Why Whop disabled this webhook. `delivery_failures` means every delivery failed for 3 days straight. `blocked_destination` means the URL resolved to a private or internal network address, which Whop never delivers to. `null` when `disabled_at` is `null`.
#[non_exhaustive]
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum WebhookListItemDisabledReason {
    DeliveryFailures,
    BlockedDestination,
    /// This variant is used for forward compatibility.
    /// If the server sends a value not recognized by the current SDK version,
    /// it will be captured here with the raw string value.
    __Unknown(String),
}
impl Serialize for WebhookListItemDisabledReason {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self {
            Self::DeliveryFailures => serializer.serialize_str("delivery_failures"),
            Self::BlockedDestination => serializer.serialize_str("blocked_destination"),
            Self::__Unknown(val) => serializer.serialize_str(val),
        }
    }
}

impl<'de> Deserialize<'de> for WebhookListItemDisabledReason {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let value = String::deserialize(deserializer)?;
        match value.as_str() {
            "delivery_failures" => Ok(Self::DeliveryFailures),
            "blocked_destination" => Ok(Self::BlockedDestination),
            _ => Ok(Self::__Unknown(value)),
        }
    }
}

impl fmt::Display for WebhookListItemDisabledReason {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::DeliveryFailures => write!(f, "delivery_failures"),
            Self::BlockedDestination => write!(f, "blocked_destination"),
            Self::__Unknown(val) => write!(f, "{}", val),
        }
    }
}
