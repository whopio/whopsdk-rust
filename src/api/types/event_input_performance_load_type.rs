pub use crate::prelude::*;

/// How the load started.
#[non_exhaustive]
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum EventInputPerformanceLoadType {
    Navigate,
    Reload,
    BackForward,
    BackForwardCache,
    Prerender,
    Restore,
    SoftNavigation,
    ColdStart,
    WarmStart,
    /// This variant is used for forward compatibility.
    /// If the server sends a value not recognized by the current SDK version,
    /// it will be captured here with the raw string value.
    __Unknown(String),
}
impl Serialize for EventInputPerformanceLoadType {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self {
            Self::Navigate => serializer.serialize_str("navigate"),
            Self::Reload => serializer.serialize_str("reload"),
            Self::BackForward => serializer.serialize_str("back_forward"),
            Self::BackForwardCache => serializer.serialize_str("back_forward_cache"),
            Self::Prerender => serializer.serialize_str("prerender"),
            Self::Restore => serializer.serialize_str("restore"),
            Self::SoftNavigation => serializer.serialize_str("soft_navigation"),
            Self::ColdStart => serializer.serialize_str("cold_start"),
            Self::WarmStart => serializer.serialize_str("warm_start"),
            Self::__Unknown(val) => serializer.serialize_str(val),
        }
    }
}

impl<'de> Deserialize<'de> for EventInputPerformanceLoadType {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let value = String::deserialize(deserializer)?;
        match value.as_str() {
            "navigate" => Ok(Self::Navigate),
            "reload" => Ok(Self::Reload),
            "back_forward" => Ok(Self::BackForward),
            "back_forward_cache" => Ok(Self::BackForwardCache),
            "prerender" => Ok(Self::Prerender),
            "restore" => Ok(Self::Restore),
            "soft_navigation" => Ok(Self::SoftNavigation),
            "cold_start" => Ok(Self::ColdStart),
            "warm_start" => Ok(Self::WarmStart),
            _ => Ok(Self::__Unknown(value)),
        }
    }
}

impl fmt::Display for EventInputPerformanceLoadType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Navigate => write!(f, "navigate"),
            Self::Reload => write!(f, "reload"),
            Self::BackForward => write!(f, "back_forward"),
            Self::BackForwardCache => write!(f, "back_forward_cache"),
            Self::Prerender => write!(f, "prerender"),
            Self::Restore => write!(f, "restore"),
            Self::SoftNavigation => write!(f, "soft_navigation"),
            Self::ColdStart => write!(f, "cold_start"),
            Self::WarmStart => write!(f, "warm_start"),
            Self::__Unknown(val) => write!(f, "{}", val),
        }
    }
}
