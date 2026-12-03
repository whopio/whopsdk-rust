pub use crate::prelude::*;

/// `property` when the column is what the row is. `metric` when it is a value measured over the row.
#[non_exhaustive]
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum StatsColumnType {
    Property,
    Metric,
    /// This variant is used for forward compatibility.
    /// If the server sends a value not recognized by the current SDK version,
    /// it will be captured here with the raw string value.
    __Unknown(String),
}
impl Serialize for StatsColumnType {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self {
            Self::Property => serializer.serialize_str("property"),
            Self::Metric => serializer.serialize_str("metric"),
            Self::__Unknown(val) => serializer.serialize_str(val),
        }
    }
}

impl<'de> Deserialize<'de> for StatsColumnType {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let value = String::deserialize(deserializer)?;
        match value.as_str() {
            "property" => Ok(Self::Property),
            "metric" => Ok(Self::Metric),
            _ => Ok(Self::__Unknown(value)),
        }
    }
}

impl fmt::Display for StatsColumnType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Property => write!(f, "property"),
            Self::Metric => write!(f, "metric"),
            Self::__Unknown(val) => write!(f, "{}", val),
        }
    }
}
