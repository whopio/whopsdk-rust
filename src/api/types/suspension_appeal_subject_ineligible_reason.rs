pub use crate::prelude::*;

/// Why a new appeal cannot be filed, or null when eligible.
#[non_exhaustive]
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum SuspensionAppealSubjectIneligibleReason {
    NotSuspended,
    AlreadySubmitted,
    DeadlinePassed,
    /// This variant is used for forward compatibility.
    /// If the server sends a value not recognized by the current SDK version,
    /// it will be captured here with the raw string value.
    __Unknown(String),
}
impl Serialize for SuspensionAppealSubjectIneligibleReason {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self {
            Self::NotSuspended => serializer.serialize_str("not_suspended"),
            Self::AlreadySubmitted => serializer.serialize_str("already_submitted"),
            Self::DeadlinePassed => serializer.serialize_str("deadline_passed"),
            Self::__Unknown(val) => serializer.serialize_str(val),
        }
    }
}

impl<'de> Deserialize<'de> for SuspensionAppealSubjectIneligibleReason {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let value = String::deserialize(deserializer)?;
        match value.as_str() {
            "not_suspended" => Ok(Self::NotSuspended),
            "already_submitted" => Ok(Self::AlreadySubmitted),
            "deadline_passed" => Ok(Self::DeadlinePassed),
            _ => Ok(Self::__Unknown(value)),
        }
    }
}

impl fmt::Display for SuspensionAppealSubjectIneligibleReason {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NotSuspended => write!(f, "not_suspended"),
            Self::AlreadySubmitted => write!(f, "already_submitted"),
            Self::DeadlinePassed => write!(f, "deadline_passed"),
            Self::__Unknown(val) => write!(f, "{}", val),
        }
    }
}
