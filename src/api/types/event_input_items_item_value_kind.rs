pub use crate::prelude::*;

/// What the amount measures. Use `currency` for money.
#[non_exhaustive]
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum EventInputItemsItemValueKind {
    Currency,
    Time,
    Distance,
    Count,
    DataSize,
    Mass,
    Energy,
    Volume,
    Area,
    /// This variant is used for forward compatibility.
    /// If the server sends a value not recognized by the current SDK version,
    /// it will be captured here with the raw string value.
    __Unknown(String),
}
impl Serialize for EventInputItemsItemValueKind {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self {
            Self::Currency => serializer.serialize_str("currency"),
            Self::Time => serializer.serialize_str("time"),
            Self::Distance => serializer.serialize_str("distance"),
            Self::Count => serializer.serialize_str("count"),
            Self::DataSize => serializer.serialize_str("data_size"),
            Self::Mass => serializer.serialize_str("mass"),
            Self::Energy => serializer.serialize_str("energy"),
            Self::Volume => serializer.serialize_str("volume"),
            Self::Area => serializer.serialize_str("area"),
            Self::__Unknown(val) => serializer.serialize_str(val),
        }
    }
}

impl<'de> Deserialize<'de> for EventInputItemsItemValueKind {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let value = String::deserialize(deserializer)?;
        match value.as_str() {
            "currency" => Ok(Self::Currency),
            "time" => Ok(Self::Time),
            "distance" => Ok(Self::Distance),
            "count" => Ok(Self::Count),
            "data_size" => Ok(Self::DataSize),
            "mass" => Ok(Self::Mass),
            "energy" => Ok(Self::Energy),
            "volume" => Ok(Self::Volume),
            "area" => Ok(Self::Area),
            _ => Ok(Self::__Unknown(value)),
        }
    }
}

impl fmt::Display for EventInputItemsItemValueKind {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Currency => write!(f, "currency"),
            Self::Time => write!(f, "time"),
            Self::Distance => write!(f, "distance"),
            Self::Count => write!(f, "count"),
            Self::DataSize => write!(f, "data_size"),
            Self::Mass => write!(f, "mass"),
            Self::Energy => write!(f, "energy"),
            Self::Volume => write!(f, "volume"),
            Self::Area => write!(f, "area"),
            Self::__Unknown(val) => write!(f, "{}", val),
        }
    }
}
