pub use crate::prelude::*;

/// How the experiment is decided. `autopilot` ends it as soon as a result is outside the margin of error, shipping the arm that won or keeping control if it lost. If its window passes with no clear result, `autopilot` keeps control. `require_approval` leaves every arm serving for the owner to end. Send `null` to leave it to the owner. Not accepted on feature flags. Omit to leave unchanged.
#[non_exhaustive]
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum UpdateExperimentsRequestDecisionMode {
    Autopilot,
    RequireApproval,
    /// This variant is used for forward compatibility.
    /// If the server sends a value not recognized by the current SDK version,
    /// it will be captured here with the raw string value.
    __Unknown(String),
}
impl Serialize for UpdateExperimentsRequestDecisionMode {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self {
            Self::Autopilot => serializer.serialize_str("autopilot"),
            Self::RequireApproval => serializer.serialize_str("require_approval"),
            Self::__Unknown(val) => serializer.serialize_str(val),
        }
    }
}

impl<'de> Deserialize<'de> for UpdateExperimentsRequestDecisionMode {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let value = String::deserialize(deserializer)?;
        match value.as_str() {
            "autopilot" => Ok(Self::Autopilot),
            "require_approval" => Ok(Self::RequireApproval),
            _ => Ok(Self::__Unknown(value)),
        }
    }
}

impl fmt::Display for UpdateExperimentsRequestDecisionMode {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Autopilot => write!(f, "autopilot"),
            Self::RequireApproval => write!(f, "require_approval"),
            Self::__Unknown(val) => write!(f, "{}", val),
        }
    }
}
