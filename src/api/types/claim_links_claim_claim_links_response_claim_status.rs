pub use crate::prelude::*;

/// Your claim of this link. `succeeded` means the money is in your balance. `pending` means an on-chain send is still finishing. `in_review` means Whop is checking the payment. After the check, the money reaches your balance, or the claim fails and the money goes back to the sender.
#[non_exhaustive]
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum ClaimClaimLinksResponseClaimStatus {
    Succeeded,
    Pending,
    InReview,
    /// This variant is used for forward compatibility.
    /// If the server sends a value not recognized by the current SDK version,
    /// it will be captured here with the raw string value.
    __Unknown(String),
}
impl Serialize for ClaimClaimLinksResponseClaimStatus {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self {
            Self::Succeeded => serializer.serialize_str("succeeded"),
            Self::Pending => serializer.serialize_str("pending"),
            Self::InReview => serializer.serialize_str("in_review"),
            Self::__Unknown(val) => serializer.serialize_str(val),
        }
    }
}

impl<'de> Deserialize<'de> for ClaimClaimLinksResponseClaimStatus {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let value = String::deserialize(deserializer)?;
        match value.as_str() {
            "succeeded" => Ok(Self::Succeeded),
            "pending" => Ok(Self::Pending),
            "in_review" => Ok(Self::InReview),
            _ => Ok(Self::__Unknown(value)),
        }
    }
}

impl fmt::Display for ClaimClaimLinksResponseClaimStatus {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Succeeded => write!(f, "succeeded"),
            Self::Pending => write!(f, "pending"),
            Self::InReview => write!(f, "in_review"),
            Self::__Unknown(val) => write!(f, "{}", val),
        }
    }
}
