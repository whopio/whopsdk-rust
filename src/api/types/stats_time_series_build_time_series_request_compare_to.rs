pub use crate::prelude::*;

#[non_exhaustive]
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum BuildTimeSeriesRequestCompareTo {
    PreviousPeriod,
    PreviousYear,
    /// This variant is used for forward compatibility.
    /// If the server sends a value not recognized by the current SDK version,
    /// it will be captured here with the raw string value.
    __Unknown(String),
}
impl Serialize for BuildTimeSeriesRequestCompareTo {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self {
            Self::PreviousPeriod => serializer.serialize_str("previous_period"),
            Self::PreviousYear => serializer.serialize_str("previous_year"),
            Self::__Unknown(val) => serializer.serialize_str(val),
        }
    }
}

impl<'de> Deserialize<'de> for BuildTimeSeriesRequestCompareTo {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let value = String::deserialize(deserializer)?;
        match value.as_str() {
            "previous_period" => Ok(Self::PreviousPeriod),
            "previous_year" => Ok(Self::PreviousYear),
            _ => Ok(Self::__Unknown(value)),
        }
    }
}

impl fmt::Display for BuildTimeSeriesRequestCompareTo {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::PreviousPeriod => write!(f, "previous_period"),
            Self::PreviousYear => write!(f, "previous_year"),
            Self::__Unknown(val) => write!(f, "{}", val),
        }
    }
}
