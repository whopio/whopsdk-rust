pub use crate::prelude::*;

/// What the actor did. A `view` is a page or a screen that became visible. A `submit` is input that the actor confirmed, such as a form. A `create` is a thing that the actor made, such as an order. A `log` is a fact that software recorded when nobody acted, such as an error.
#[non_exhaustive]
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum EventInputType {
    View,
    Impression,
    Click,
    Input,
    Submit,
    Identify,
    Create,
    Update,
    Delete,
    Log,
    /// This variant is used for forward compatibility.
    /// If the server sends a value not recognized by the current SDK version,
    /// it will be captured here with the raw string value.
    __Unknown(String),
}
impl Serialize for EventInputType {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self {
            Self::View => serializer.serialize_str("view"),
            Self::Impression => serializer.serialize_str("impression"),
            Self::Click => serializer.serialize_str("click"),
            Self::Input => serializer.serialize_str("input"),
            Self::Submit => serializer.serialize_str("submit"),
            Self::Identify => serializer.serialize_str("identify"),
            Self::Create => serializer.serialize_str("create"),
            Self::Update => serializer.serialize_str("update"),
            Self::Delete => serializer.serialize_str("delete"),
            Self::Log => serializer.serialize_str("log"),
            Self::__Unknown(val) => serializer.serialize_str(val),
        }
    }
}

impl<'de> Deserialize<'de> for EventInputType {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let value = String::deserialize(deserializer)?;
        match value.as_str() {
            "view" => Ok(Self::View),
            "impression" => Ok(Self::Impression),
            "click" => Ok(Self::Click),
            "input" => Ok(Self::Input),
            "submit" => Ok(Self::Submit),
            "identify" => Ok(Self::Identify),
            "create" => Ok(Self::Create),
            "update" => Ok(Self::Update),
            "delete" => Ok(Self::Delete),
            "log" => Ok(Self::Log),
            _ => Ok(Self::__Unknown(value)),
        }
    }
}

impl fmt::Display for EventInputType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::View => write!(f, "view"),
            Self::Impression => write!(f, "impression"),
            Self::Click => write!(f, "click"),
            Self::Input => write!(f, "input"),
            Self::Submit => write!(f, "submit"),
            Self::Identify => write!(f, "identify"),
            Self::Create => write!(f, "create"),
            Self::Update => write!(f, "update"),
            Self::Delete => write!(f, "delete"),
            Self::Log => write!(f, "log"),
            Self::__Unknown(val) => write!(f, "{}", val),
        }
    }
}
