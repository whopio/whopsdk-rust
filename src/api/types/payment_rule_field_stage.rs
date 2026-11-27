pub use crate::prelude::*;

/// When a rule on this field runs. An `after_authorization` field reads the bank's answer, so its rule runs after the bank authorizes the card. A rule cannot mix fields from both stages.
#[non_exhaustive]
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum PaymentRuleFieldStage {
    BeforeAuthorization,
    AfterAuthorization,
    /// This variant is used for forward compatibility.
    /// If the server sends a value not recognized by the current SDK version,
    /// it will be captured here with the raw string value.
    __Unknown(String),
}
impl Serialize for PaymentRuleFieldStage {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self {
            Self::BeforeAuthorization => serializer.serialize_str("before_authorization"),
            Self::AfterAuthorization => serializer.serialize_str("after_authorization"),
            Self::__Unknown(val) => serializer.serialize_str(val),
        }
    }
}

impl<'de> Deserialize<'de> for PaymentRuleFieldStage {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let value = String::deserialize(deserializer)?;
        match value.as_str() {
            "before_authorization" => Ok(Self::BeforeAuthorization),
            "after_authorization" => Ok(Self::AfterAuthorization),
            _ => Ok(Self::__Unknown(value)),
        }
    }
}

impl fmt::Display for PaymentRuleFieldStage {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::BeforeAuthorization => write!(f, "before_authorization"),
            Self::AfterAuthorization => write!(f, "after_authorization"),
            Self::__Unknown(val) => write!(f, "{}", val),
        }
    }
}
