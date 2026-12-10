pub use crate::prelude::*;

/// The kind of software.
#[non_exhaustive]
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum EventInputClientType {
    Web,
    App,
    Cli,
    /// This variant is used for forward compatibility.
    /// If the server sends a value not recognized by the current SDK version,
    /// it will be captured here with the raw string value.
    __Unknown(String),
}
impl Serialize for EventInputClientType {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self {
            Self::Web => serializer.serialize_str("web"),
            Self::App => serializer.serialize_str("app"),
            Self::Cli => serializer.serialize_str("cli"),
            Self::__Unknown(val) => serializer.serialize_str(val),
        }
    }
}

impl<'de> Deserialize<'de> for EventInputClientType {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let value = String::deserialize(deserializer)?;
        match value.as_str() {
            "web" => Ok(Self::Web),
            "app" => Ok(Self::App),
            "cli" => Ok(Self::Cli),
            _ => Ok(Self::__Unknown(value)),
        }
    }
}

impl fmt::Display for EventInputClientType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Web => write!(f, "web"),
            Self::App => write!(f, "app"),
            Self::Cli => write!(f, "cli"),
            Self::__Unknown(val) => write!(f, "{}", val),
        }
    }
}
