pub use crate::prelude::*;

#[non_exhaustive]
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum ListChannelsRequestIncludeMembers {
    Current,
    CurrentAndDeleted,
    /// This variant is used for forward compatibility.
    /// If the server sends a value not recognized by the current SDK version,
    /// it will be captured here with the raw string value.
    __Unknown(String),
}
impl Serialize for ListChannelsRequestIncludeMembers {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self {
            Self::Current => serializer.serialize_str("current"),
            Self::CurrentAndDeleted => serializer.serialize_str("current_and_deleted"),
            Self::__Unknown(val) => serializer.serialize_str(val),
        }
    }
}

impl<'de> Deserialize<'de> for ListChannelsRequestIncludeMembers {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let value = String::deserialize(deserializer)?;
        match value.as_str() {
            "current" => Ok(Self::Current),
            "current_and_deleted" => Ok(Self::CurrentAndDeleted),
            _ => Ok(Self::__Unknown(value)),
        }
    }
}

impl fmt::Display for ListChannelsRequestIncludeMembers {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Current => write!(f, "current"),
            Self::CurrentAndDeleted => write!(f, "current_and_deleted"),
            Self::__Unknown(val) => write!(f, "{}", val),
        }
    }
}
