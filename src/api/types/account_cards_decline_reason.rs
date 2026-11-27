pub use crate::prelude::*;

/// Reason the card issuer declined the application. `unsupported_state` replaces `unsupported_region` for a verified person or business in the United States. `compliance` covers sanctions, politically exposed person, and adverse media checks. `other` covers reasons that are not in this list. `null` when `status` is not `denied`, or when the issuer did not decline the application.
#[non_exhaustive]
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum AccountCardsDeclineReason {
    CompromisedIdentity,
    Duplicate,
    UnsupportedRegion,
    Compliance,
    Fraud,
    VerificationFailed,
    UnsupportedState,
    Other,
    /// This variant is used for forward compatibility.
    /// If the server sends a value not recognized by the current SDK version,
    /// it will be captured here with the raw string value.
    __Unknown(String),
}
impl Serialize for AccountCardsDeclineReason {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self {
            Self::CompromisedIdentity => serializer.serialize_str("compromised_identity"),
            Self::Duplicate => serializer.serialize_str("duplicate"),
            Self::UnsupportedRegion => serializer.serialize_str("unsupported_region"),
            Self::Compliance => serializer.serialize_str("compliance"),
            Self::Fraud => serializer.serialize_str("fraud"),
            Self::VerificationFailed => serializer.serialize_str("verification_failed"),
            Self::UnsupportedState => serializer.serialize_str("unsupported_state"),
            Self::Other => serializer.serialize_str("other"),
            Self::__Unknown(val) => serializer.serialize_str(val),
        }
    }
}

impl<'de> Deserialize<'de> for AccountCardsDeclineReason {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let value = String::deserialize(deserializer)?;
        match value.as_str() {
            "compromised_identity" => Ok(Self::CompromisedIdentity),
            "duplicate" => Ok(Self::Duplicate),
            "unsupported_region" => Ok(Self::UnsupportedRegion),
            "compliance" => Ok(Self::Compliance),
            "fraud" => Ok(Self::Fraud),
            "verification_failed" => Ok(Self::VerificationFailed),
            "unsupported_state" => Ok(Self::UnsupportedState),
            "other" => Ok(Self::Other),
            _ => Ok(Self::__Unknown(value)),
        }
    }
}

impl fmt::Display for AccountCardsDeclineReason {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::CompromisedIdentity => write!(f, "compromised_identity"),
            Self::Duplicate => write!(f, "duplicate"),
            Self::UnsupportedRegion => write!(f, "unsupported_region"),
            Self::Compliance => write!(f, "compliance"),
            Self::Fraud => write!(f, "fraud"),
            Self::VerificationFailed => write!(f, "verification_failed"),
            Self::UnsupportedState => write!(f, "unsupported_state"),
            Self::Other => write!(f, "other"),
            Self::__Unknown(val) => write!(f, "{}", val),
        }
    }
}
