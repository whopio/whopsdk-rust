pub use crate::prelude::*;

/// Delivery channel the preference applies to. Omit it (or pass `null`) to apply the preference to every channel. Email is the exception when the topic's `every_channel_covers_email` is `false`.
#[non_exhaustive]
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum SetNotificationsRequestPreferencesItemScopeChannel {
    InApp,
    Mobile,
    Email,
    /// This variant is used for forward compatibility.
    /// If the server sends a value not recognized by the current SDK version,
    /// it will be captured here with the raw string value.
    __Unknown(String),
}
impl Serialize for SetNotificationsRequestPreferencesItemScopeChannel {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self {
            Self::InApp => serializer.serialize_str("in_app"),
            Self::Mobile => serializer.serialize_str("mobile"),
            Self::Email => serializer.serialize_str("email"),
            Self::__Unknown(val) => serializer.serialize_str(val),
        }
    }
}

impl<'de> Deserialize<'de> for SetNotificationsRequestPreferencesItemScopeChannel {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let value = String::deserialize(deserializer)?;
        match value.as_str() {
            "in_app" => Ok(Self::InApp),
            "mobile" => Ok(Self::Mobile),
            "email" => Ok(Self::Email),
            _ => Ok(Self::__Unknown(value)),
        }
    }
}

impl fmt::Display for SetNotificationsRequestPreferencesItemScopeChannel {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InApp => write!(f, "in_app"),
            Self::Mobile => write!(f, "mobile"),
            Self::Email => write!(f, "email"),
            Self::__Unknown(val) => write!(f, "{}", val),
        }
    }
}
