pub use crate::prelude::*;

/// Attests that the buyer was told the card will be saved for later charges. `off_session` for merchant-initiated charges, `on_session` for buyer-present ones.
#[non_exhaustive]
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum CreateDirectRequestSetupFutureUsage {
    OffSession,
    OnSession,
    /// This variant is used for forward compatibility.
    /// If the server sends a value not recognized by the current SDK version,
    /// it will be captured here with the raw string value.
    __Unknown(String),
}
impl Serialize for CreateDirectRequestSetupFutureUsage {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self {
            Self::OffSession => serializer.serialize_str("off_session"),
            Self::OnSession => serializer.serialize_str("on_session"),
            Self::__Unknown(val) => serializer.serialize_str(val),
        }
    }
}

impl<'de> Deserialize<'de> for CreateDirectRequestSetupFutureUsage {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let value = String::deserialize(deserializer)?;
        match value.as_str() {
            "off_session" => Ok(Self::OffSession),
            "on_session" => Ok(Self::OnSession),
            _ => Ok(Self::__Unknown(value)),
        }
    }
}

impl fmt::Display for CreateDirectRequestSetupFutureUsage {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::OffSession => write!(f, "off_session"),
            Self::OnSession => write!(f, "on_session"),
            Self::__Unknown(val) => write!(f, "{}", val),
        }
    }
}
