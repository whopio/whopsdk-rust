pub use crate::prelude::*;

/// Image to download: the `front` or `back` of the identity document, or the `selfie`. A passport has no `back`.
#[non_exhaustive]
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum GenerateDocumentUrlVerificationsRequestDocument {
    Front,
    Back,
    Selfie,
    /// This variant is used for forward compatibility.
    /// If the server sends a value not recognized by the current SDK version,
    /// it will be captured here with the raw string value.
    __Unknown(String),
}
impl Serialize for GenerateDocumentUrlVerificationsRequestDocument {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self {
            Self::Front => serializer.serialize_str("front"),
            Self::Back => serializer.serialize_str("back"),
            Self::Selfie => serializer.serialize_str("selfie"),
            Self::__Unknown(val) => serializer.serialize_str(val),
        }
    }
}

impl<'de> Deserialize<'de> for GenerateDocumentUrlVerificationsRequestDocument {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let value = String::deserialize(deserializer)?;
        match value.as_str() {
            "front" => Ok(Self::Front),
            "back" => Ok(Self::Back),
            "selfie" => Ok(Self::Selfie),
            _ => Ok(Self::__Unknown(value)),
        }
    }
}

impl fmt::Display for GenerateDocumentUrlVerificationsRequestDocument {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Front => write!(f, "front"),
            Self::Back => write!(f, "back"),
            Self::Selfie => write!(f, "selfie"),
            Self::__Unknown(val) => write!(f, "{}", val),
        }
    }
}
