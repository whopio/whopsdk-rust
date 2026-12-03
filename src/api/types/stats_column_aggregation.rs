pub use crate::prelude::*;

/// Report metrics only. How the metric became one value over each period. `null` when the metric has one value for the full period.
#[non_exhaustive]
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum StatsColumnAggregation {
    Sum,
    Average,
    Last,
    /// This variant is used for forward compatibility.
    /// If the server sends a value not recognized by the current SDK version,
    /// it will be captured here with the raw string value.
    __Unknown(String),
}
impl Serialize for StatsColumnAggregation {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self {
            Self::Sum => serializer.serialize_str("sum"),
            Self::Average => serializer.serialize_str("average"),
            Self::Last => serializer.serialize_str("last"),
            Self::__Unknown(val) => serializer.serialize_str(val),
        }
    }
}

impl<'de> Deserialize<'de> for StatsColumnAggregation {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let value = String::deserialize(deserializer)?;
        match value.as_str() {
            "sum" => Ok(Self::Sum),
            "average" => Ok(Self::Average),
            "last" => Ok(Self::Last),
            _ => Ok(Self::__Unknown(value)),
        }
    }
}

impl fmt::Display for StatsColumnAggregation {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Sum => write!(f, "sum"),
            Self::Average => write!(f, "average"),
            Self::Last => write!(f, "last"),
            Self::__Unknown(val) => write!(f, "{}", val),
        }
    }
}
