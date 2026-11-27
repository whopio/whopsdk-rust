pub use crate::prelude::*;

/// `queued` waits for generation. `pending` is being generated or prepared. `ready` can run. `running` is sending its API calls. `executed` was carried out. `incomplete` ended before it was carried out. `superseded` was rejected or replaced.
#[non_exhaustive]
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum EconomicIntelligenceStatus {
    Queued,
    Pending,
    Ready,
    Running,
    Executed,
    Incomplete,
    Superseded,
    /// This variant is used for forward compatibility.
    /// If the server sends a value not recognized by the current SDK version,
    /// it will be captured here with the raw string value.
    __Unknown(String),
}
impl Serialize for EconomicIntelligenceStatus {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self {
            Self::Queued => serializer.serialize_str("queued"),
            Self::Pending => serializer.serialize_str("pending"),
            Self::Ready => serializer.serialize_str("ready"),
            Self::Running => serializer.serialize_str("running"),
            Self::Executed => serializer.serialize_str("executed"),
            Self::Incomplete => serializer.serialize_str("incomplete"),
            Self::Superseded => serializer.serialize_str("superseded"),
            Self::__Unknown(val) => serializer.serialize_str(val),
        }
    }
}

impl<'de> Deserialize<'de> for EconomicIntelligenceStatus {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let value = String::deserialize(deserializer)?;
        match value.as_str() {
            "queued" => Ok(Self::Queued),
            "pending" => Ok(Self::Pending),
            "ready" => Ok(Self::Ready),
            "running" => Ok(Self::Running),
            "executed" => Ok(Self::Executed),
            "incomplete" => Ok(Self::Incomplete),
            "superseded" => Ok(Self::Superseded),
            _ => Ok(Self::__Unknown(value)),
        }
    }
}

impl fmt::Display for EconomicIntelligenceStatus {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Queued => write!(f, "queued"),
            Self::Pending => write!(f, "pending"),
            Self::Ready => write!(f, "ready"),
            Self::Running => write!(f, "running"),
            Self::Executed => write!(f, "executed"),
            Self::Incomplete => write!(f, "incomplete"),
            Self::Superseded => write!(f, "superseded"),
            Self::__Unknown(val) => write!(f, "{}", val),
        }
    }
}
