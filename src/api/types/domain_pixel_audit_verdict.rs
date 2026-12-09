pub use crate::prelude::*;

/// The result of the latest audit. `healthy`: tracking works on the pages checked. `issues_found`: the audit proved problems the account has to fix. `needs_review`: the audit found likely problems it could not prove.
#[non_exhaustive]
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum DomainPixelAuditVerdict {
    Healthy,
    IssuesFound,
    NeedsReview,
    /// This variant is used for forward compatibility.
    /// If the server sends a value not recognized by the current SDK version,
    /// it will be captured here with the raw string value.
    __Unknown(String),
}
impl Serialize for DomainPixelAuditVerdict {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self {
            Self::Healthy => serializer.serialize_str("healthy"),
            Self::IssuesFound => serializer.serialize_str("issues_found"),
            Self::NeedsReview => serializer.serialize_str("needs_review"),
            Self::__Unknown(val) => serializer.serialize_str(val),
        }
    }
}

impl<'de> Deserialize<'de> for DomainPixelAuditVerdict {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let value = String::deserialize(deserializer)?;
        match value.as_str() {
            "healthy" => Ok(Self::Healthy),
            "issues_found" => Ok(Self::IssuesFound),
            "needs_review" => Ok(Self::NeedsReview),
            _ => Ok(Self::__Unknown(value)),
        }
    }
}

impl fmt::Display for DomainPixelAuditVerdict {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Healthy => write!(f, "healthy"),
            Self::IssuesFound => write!(f, "issues_found"),
            Self::NeedsReview => write!(f, "needs_review"),
            Self::__Unknown(val) => write!(f, "{}", val),
        }
    }
}
