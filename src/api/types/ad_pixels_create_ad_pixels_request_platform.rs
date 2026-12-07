pub use crate::prelude::*;

/// The ad platform the pixel belongs to.
#[non_exhaustive]
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum CreateAdPixelsRequestPlatform {
    Meta,
    Tiktok,
    Google,
    Thrad,
    Applovin,
    Taboola,
    Newsbreak,
    /// This variant is used for forward compatibility.
    /// If the server sends a value not recognized by the current SDK version,
    /// it will be captured here with the raw string value.
    __Unknown(String),
}
impl Serialize for CreateAdPixelsRequestPlatform {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self {
            Self::Meta => serializer.serialize_str("meta"),
            Self::Tiktok => serializer.serialize_str("tiktok"),
            Self::Google => serializer.serialize_str("google"),
            Self::Thrad => serializer.serialize_str("thrad"),
            Self::Applovin => serializer.serialize_str("applovin"),
            Self::Taboola => serializer.serialize_str("taboola"),
            Self::Newsbreak => serializer.serialize_str("newsbreak"),
            Self::__Unknown(val) => serializer.serialize_str(val),
        }
    }
}

impl<'de> Deserialize<'de> for CreateAdPixelsRequestPlatform {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let value = String::deserialize(deserializer)?;
        match value.as_str() {
            "meta" => Ok(Self::Meta),
            "tiktok" => Ok(Self::Tiktok),
            "google" => Ok(Self::Google),
            "thrad" => Ok(Self::Thrad),
            "applovin" => Ok(Self::Applovin),
            "taboola" => Ok(Self::Taboola),
            "newsbreak" => Ok(Self::Newsbreak),
            _ => Ok(Self::__Unknown(value)),
        }
    }
}

impl fmt::Display for CreateAdPixelsRequestPlatform {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Meta => write!(f, "meta"),
            Self::Tiktok => write!(f, "tiktok"),
            Self::Google => write!(f, "google"),
            Self::Thrad => write!(f, "thrad"),
            Self::Applovin => write!(f, "applovin"),
            Self::Taboola => write!(f, "taboola"),
            Self::Newsbreak => write!(f, "newsbreak"),
            Self::__Unknown(val) => write!(f, "{}", val),
        }
    }
}
