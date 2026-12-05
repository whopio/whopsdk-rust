pub use crate::prelude::*;

/// `previewing` reads the source. `ready` has a preview and waits for you to start it. `running` writes the data. `awaiting_transfer` is a Stripe import that wrote everything it could and waits for Stripe to send the saved cards, which subscriptions and payment methods need. `completed` and `failed` are final.
#[non_exhaustive]
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum ImportStatus {
    Previewing,
    Ready,
    Running,
    AwaitingTransfer,
    Completed,
    Failed,
    /// This variant is used for forward compatibility.
    /// If the server sends a value not recognized by the current SDK version,
    /// it will be captured here with the raw string value.
    __Unknown(String),
}
impl Serialize for ImportStatus {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self {
            Self::Previewing => serializer.serialize_str("previewing"),
            Self::Ready => serializer.serialize_str("ready"),
            Self::Running => serializer.serialize_str("running"),
            Self::AwaitingTransfer => serializer.serialize_str("awaiting_transfer"),
            Self::Completed => serializer.serialize_str("completed"),
            Self::Failed => serializer.serialize_str("failed"),
            Self::__Unknown(val) => serializer.serialize_str(val),
        }
    }
}

impl<'de> Deserialize<'de> for ImportStatus {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let value = String::deserialize(deserializer)?;
        match value.as_str() {
            "previewing" => Ok(Self::Previewing),
            "ready" => Ok(Self::Ready),
            "running" => Ok(Self::Running),
            "awaiting_transfer" => Ok(Self::AwaitingTransfer),
            "completed" => Ok(Self::Completed),
            "failed" => Ok(Self::Failed),
            _ => Ok(Self::__Unknown(value)),
        }
    }
}

impl fmt::Display for ImportStatus {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Previewing => write!(f, "previewing"),
            Self::Ready => write!(f, "ready"),
            Self::Running => write!(f, "running"),
            Self::AwaitingTransfer => write!(f, "awaiting_transfer"),
            Self::Completed => write!(f, "completed"),
            Self::Failed => write!(f, "failed"),
            Self::__Unknown(val) => write!(f, "{}", val),
        }
    }
}
