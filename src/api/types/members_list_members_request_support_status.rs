pub use crate::prelude::*;

#[non_exhaustive]
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum ListMembersRequestSupportStatus {
    NeedsReply,
    Responded,
    Resolved,
    /// This variant is used for forward compatibility.
    /// If the server sends a value not recognized by the current SDK version,
    /// it will be captured here with the raw string value.
    __Unknown(String),
}
impl Serialize for ListMembersRequestSupportStatus {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self {
            Self::NeedsReply => serializer.serialize_str("needs_reply"),
            Self::Responded => serializer.serialize_str("responded"),
            Self::Resolved => serializer.serialize_str("resolved"),
            Self::__Unknown(val) => serializer.serialize_str(val),
        }
    }
}

impl<'de> Deserialize<'de> for ListMembersRequestSupportStatus {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let value = String::deserialize(deserializer)?;
        match value.as_str() {
            "needs_reply" => Ok(Self::NeedsReply),
            "responded" => Ok(Self::Responded),
            "resolved" => Ok(Self::Resolved),
            _ => Ok(Self::__Unknown(value)),
        }
    }
}

impl fmt::Display for ListMembersRequestSupportStatus {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NeedsReply => write!(f, "needs_reply"),
            Self::Responded => write!(f, "responded"),
            Self::Resolved => write!(f, "resolved"),
            Self::__Unknown(val) => write!(f, "{}", val),
        }
    }
}
