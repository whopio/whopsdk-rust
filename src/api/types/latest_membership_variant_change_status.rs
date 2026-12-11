pub use crate::prelude::*;

/// `pending` while payment or application is unresolved, `applied` once the variant changes, or `failed` if the charge failed or was canceled. Whop keeps reconciling unresolved payments after 24 hours and refunds any capture after that window. `refund_processing`, `refunded`, and `refund_failed` mean the charge succeeded but the change could not apply.
#[non_exhaustive]
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum LatestMembershipVariantChangeStatus {
    Pending,
    Applied,
    Failed,
    RefundProcessing,
    RefundFailed,
    Refunded,
    /// This variant is used for forward compatibility.
    /// If the server sends a value not recognized by the current SDK version,
    /// it will be captured here with the raw string value.
    __Unknown(String),
}
impl Serialize for LatestMembershipVariantChangeStatus {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self {
            Self::Pending => serializer.serialize_str("pending"),
            Self::Applied => serializer.serialize_str("applied"),
            Self::Failed => serializer.serialize_str("failed"),
            Self::RefundProcessing => serializer.serialize_str("refund_processing"),
            Self::RefundFailed => serializer.serialize_str("refund_failed"),
            Self::Refunded => serializer.serialize_str("refunded"),
            Self::__Unknown(val) => serializer.serialize_str(val),
        }
    }
}

impl<'de> Deserialize<'de> for LatestMembershipVariantChangeStatus {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let value = String::deserialize(deserializer)?;
        match value.as_str() {
            "pending" => Ok(Self::Pending),
            "applied" => Ok(Self::Applied),
            "failed" => Ok(Self::Failed),
            "refund_processing" => Ok(Self::RefundProcessing),
            "refund_failed" => Ok(Self::RefundFailed),
            "refunded" => Ok(Self::Refunded),
            _ => Ok(Self::__Unknown(value)),
        }
    }
}

impl fmt::Display for LatestMembershipVariantChangeStatus {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Pending => write!(f, "pending"),
            Self::Applied => write!(f, "applied"),
            Self::Failed => write!(f, "failed"),
            Self::RefundProcessing => write!(f, "refund_processing"),
            Self::RefundFailed => write!(f, "refund_failed"),
            Self::Refunded => write!(f, "refunded"),
            Self::__Unknown(val) => write!(f, "{}", val),
        }
    }
}
