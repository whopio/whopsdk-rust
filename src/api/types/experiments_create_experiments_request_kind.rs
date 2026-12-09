pub use crate::prelude::*;

/// `experiment` assigns its subjects to arms and takes `variants`. `beforeafter` compares a change with the period before it: it assigns nobody and reads `target_stats`, or its `related_resource`'s primary stats when left out. Defaults to `experiment`.
#[non_exhaustive]
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum CreateExperimentsRequestKind {
    Experiment,
    Beforeafter,
    /// This variant is used for forward compatibility.
    /// If the server sends a value not recognized by the current SDK version,
    /// it will be captured here with the raw string value.
    __Unknown(String),
}
impl Serialize for CreateExperimentsRequestKind {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self {
            Self::Experiment => serializer.serialize_str("experiment"),
            Self::Beforeafter => serializer.serialize_str("beforeafter"),
            Self::__Unknown(val) => serializer.serialize_str(val),
        }
    }
}

impl<'de> Deserialize<'de> for CreateExperimentsRequestKind {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let value = String::deserialize(deserializer)?;
        match value.as_str() {
            "experiment" => Ok(Self::Experiment),
            "beforeafter" => Ok(Self::Beforeafter),
            _ => Ok(Self::__Unknown(value)),
        }
    }
}

impl fmt::Display for CreateExperimentsRequestKind {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Experiment => write!(f, "experiment"),
            Self::Beforeafter => write!(f, "beforeafter"),
            Self::__Unknown(val) => write!(f, "{}", val),
        }
    }
}
