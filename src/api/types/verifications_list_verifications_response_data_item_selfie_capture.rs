pub use crate::prelude::*;

/// How the selfie is taken. `liveness` is a live camera check. `upload` is a photo sent as a file.
#[non_exhaustive]
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum ListVerificationsResponseDataItemSelfieCapture {
    Upload,
    Liveness,
    /// This variant is used for forward compatibility.
    /// If the server sends a value not recognized by the current SDK version,
    /// it will be captured here with the raw string value.
    __Unknown(String),
}
impl Serialize for ListVerificationsResponseDataItemSelfieCapture {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self {
            Self::Upload => serializer.serialize_str("upload"),
            Self::Liveness => serializer.serialize_str("liveness"),
            Self::__Unknown(val) => serializer.serialize_str(val),
        }
    }
}

impl<'de> Deserialize<'de> for ListVerificationsResponseDataItemSelfieCapture {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let value = String::deserialize(deserializer)?;
        match value.as_str() {
            "upload" => Ok(Self::Upload),
            "liveness" => Ok(Self::Liveness),
            _ => Ok(Self::__Unknown(value)),
        }
    }
}

impl fmt::Display for ListVerificationsResponseDataItemSelfieCapture {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Upload => write!(f, "upload"),
            Self::Liveness => write!(f, "liveness"),
            Self::__Unknown(val) => write!(f, "{}", val),
        }
    }
}
