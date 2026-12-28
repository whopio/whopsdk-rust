pub use crate::prelude::*;

/// Where the livestream is in its lifecycle. `scheduled` until the host goes live, `live` while it streams, and `ended` after. A scheduled livestream that does not start within an hour of `scheduled_at` is deleted.
#[non_exhaustive]
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum LivestreamStatus {
    Scheduled,
    Live,
    Ended,
    /// This variant is used for forward compatibility.
    /// If the server sends a value not recognized by the current SDK version,
    /// it will be captured here with the raw string value.
    __Unknown(String),
}
impl Serialize for LivestreamStatus {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self {
            Self::Scheduled => serializer.serialize_str("scheduled"),
            Self::Live => serializer.serialize_str("live"),
            Self::Ended => serializer.serialize_str("ended"),
            Self::__Unknown(val) => serializer.serialize_str(val),
        }
    }
}

impl<'de> Deserialize<'de> for LivestreamStatus {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let value = String::deserialize(deserializer)?;
        match value.as_str() {
            "scheduled" => Ok(Self::Scheduled),
            "live" => Ok(Self::Live),
            "ended" => Ok(Self::Ended),
            _ => Ok(Self::__Unknown(value)),
        }
    }
}

impl fmt::Display for LivestreamStatus {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Scheduled => write!(f, "scheduled"),
            Self::Live => write!(f, "live"),
            Self::Ended => write!(f, "ended"),
            Self::__Unknown(val) => write!(f, "{}", val),
        }
    }
}
