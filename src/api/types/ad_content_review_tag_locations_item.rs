pub use crate::prelude::*;

/// Where on the ad the review found this. `creative` is the image or video, and `audio` is what is said or heard in it. `copy` is the ad's text, and `destination` is the landing page. Empty on reviews saved before findings recorded where they were found.
#[non_exhaustive]
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum AdContentReviewTagLocationsItem {
    Creative,
    Audio,
    Copy,
    Destination,
    /// This variant is used for forward compatibility.
    /// If the server sends a value not recognized by the current SDK version,
    /// it will be captured here with the raw string value.
    __Unknown(String),
}
impl Serialize for AdContentReviewTagLocationsItem {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self {
            Self::Creative => serializer.serialize_str("creative"),
            Self::Audio => serializer.serialize_str("audio"),
            Self::Copy => serializer.serialize_str("copy"),
            Self::Destination => serializer.serialize_str("destination"),
            Self::__Unknown(val) => serializer.serialize_str(val),
        }
    }
}

impl<'de> Deserialize<'de> for AdContentReviewTagLocationsItem {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let value = String::deserialize(deserializer)?;
        match value.as_str() {
            "creative" => Ok(Self::Creative),
            "audio" => Ok(Self::Audio),
            "copy" => Ok(Self::Copy),
            "destination" => Ok(Self::Destination),
            _ => Ok(Self::__Unknown(value)),
        }
    }
}

impl fmt::Display for AdContentReviewTagLocationsItem {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Creative => write!(f, "creative"),
            Self::Audio => write!(f, "audio"),
            Self::Copy => write!(f, "copy"),
            Self::Destination => write!(f, "destination"),
            Self::__Unknown(val) => write!(f, "{}", val),
        }
    }
}
