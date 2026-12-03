pub use crate::prelude::*;

#[non_exhaustive]
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum SearchMessagesRequestContentTypesItem {
    Image,
    Video,
    Audio,
    File,
    Poll,
    Link,
    Embed,
    /// This variant is used for forward compatibility.
    /// If the server sends a value not recognized by the current SDK version,
    /// it will be captured here with the raw string value.
    __Unknown(String),
}
impl Serialize for SearchMessagesRequestContentTypesItem {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self {
            Self::Image => serializer.serialize_str("image"),
            Self::Video => serializer.serialize_str("video"),
            Self::Audio => serializer.serialize_str("audio"),
            Self::File => serializer.serialize_str("file"),
            Self::Poll => serializer.serialize_str("poll"),
            Self::Link => serializer.serialize_str("link"),
            Self::Embed => serializer.serialize_str("embed"),
            Self::__Unknown(val) => serializer.serialize_str(val),
        }
    }
}

impl<'de> Deserialize<'de> for SearchMessagesRequestContentTypesItem {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let value = String::deserialize(deserializer)?;
        match value.as_str() {
            "image" => Ok(Self::Image),
            "video" => Ok(Self::Video),
            "audio" => Ok(Self::Audio),
            "file" => Ok(Self::File),
            "poll" => Ok(Self::Poll),
            "link" => Ok(Self::Link),
            "embed" => Ok(Self::Embed),
            _ => Ok(Self::__Unknown(value)),
        }
    }
}

impl fmt::Display for SearchMessagesRequestContentTypesItem {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Image => write!(f, "image"),
            Self::Video => write!(f, "video"),
            Self::Audio => write!(f, "audio"),
            Self::File => write!(f, "file"),
            Self::Poll => write!(f, "poll"),
            Self::Link => write!(f, "link"),
            Self::Embed => write!(f, "embed"),
            Self::__Unknown(val) => write!(f, "{}", val),
        }
    }
}
