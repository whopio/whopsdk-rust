pub use crate::prelude::*;

/// Value of `mode` that the cohorts take.
#[non_exhaustive]
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum ListStatsResponseDataItemCohortAnchorsItemMode {
    Global,
    Owner,
    Partners,
    Platforms,
    Public,
    /// This variant is used for forward compatibility.
    /// If the server sends a value not recognized by the current SDK version,
    /// it will be captured here with the raw string value.
    __Unknown(String),
}
impl Serialize for ListStatsResponseDataItemCohortAnchorsItemMode {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self {
            Self::Global => serializer.serialize_str("global"),
            Self::Owner => serializer.serialize_str("owner"),
            Self::Partners => serializer.serialize_str("partners"),
            Self::Platforms => serializer.serialize_str("platforms"),
            Self::Public => serializer.serialize_str("public"),
            Self::__Unknown(val) => serializer.serialize_str(val),
        }
    }
}

impl<'de> Deserialize<'de> for ListStatsResponseDataItemCohortAnchorsItemMode {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let value = String::deserialize(deserializer)?;
        match value.as_str() {
            "global" => Ok(Self::Global),
            "owner" => Ok(Self::Owner),
            "partners" => Ok(Self::Partners),
            "platforms" => Ok(Self::Platforms),
            "public" => Ok(Self::Public),
            _ => Ok(Self::__Unknown(value)),
        }
    }
}

impl fmt::Display for ListStatsResponseDataItemCohortAnchorsItemMode {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Global => write!(f, "global"),
            Self::Owner => write!(f, "owner"),
            Self::Partners => write!(f, "partners"),
            Self::Platforms => write!(f, "platforms"),
            Self::Public => write!(f, "public"),
            Self::__Unknown(val) => write!(f, "{}", val),
        }
    }
}
