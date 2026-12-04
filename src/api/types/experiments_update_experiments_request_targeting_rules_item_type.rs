pub use crate::prelude::*;

/// What the rule does to the subjects it matches. `include` lets them in. `exclude` keeps them out, even when an `include` rule matches them. Defaults to `include`.
#[non_exhaustive]
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum UpdateExperimentsRequestTargetingRulesItemType {
    Include,
    Exclude,
    /// This variant is used for forward compatibility.
    /// If the server sends a value not recognized by the current SDK version,
    /// it will be captured here with the raw string value.
    __Unknown(String),
}
impl Serialize for UpdateExperimentsRequestTargetingRulesItemType {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self {
            Self::Include => serializer.serialize_str("include"),
            Self::Exclude => serializer.serialize_str("exclude"),
            Self::__Unknown(val) => serializer.serialize_str(val),
        }
    }
}

impl<'de> Deserialize<'de> for UpdateExperimentsRequestTargetingRulesItemType {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let value = String::deserialize(deserializer)?;
        match value.as_str() {
            "include" => Ok(Self::Include),
            "exclude" => Ok(Self::Exclude),
            _ => Ok(Self::__Unknown(value)),
        }
    }
}

impl fmt::Display for UpdateExperimentsRequestTargetingRulesItemType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Include => write!(f, "include"),
            Self::Exclude => write!(f, "exclude"),
            Self::__Unknown(val) => write!(f, "{}", val),
        }
    }
}
