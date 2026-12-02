pub use crate::prelude::*;

/// Black and white conversion of the logo.
#[non_exhaustive]
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum UpdatePreferencesRequestPosReceiptLogoStyle {
    Shaded,
    Sharp,
    /// This variant is used for forward compatibility.
    /// If the server sends a value not recognized by the current SDK version,
    /// it will be captured here with the raw string value.
    __Unknown(String),
}
impl Serialize for UpdatePreferencesRequestPosReceiptLogoStyle {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self {
            Self::Shaded => serializer.serialize_str("shaded"),
            Self::Sharp => serializer.serialize_str("sharp"),
            Self::__Unknown(val) => serializer.serialize_str(val),
        }
    }
}

impl<'de> Deserialize<'de> for UpdatePreferencesRequestPosReceiptLogoStyle {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let value = String::deserialize(deserializer)?;
        match value.as_str() {
            "shaded" => Ok(Self::Shaded),
            "sharp" => Ok(Self::Sharp),
            _ => Ok(Self::__Unknown(value)),
        }
    }
}

impl fmt::Display for UpdatePreferencesRequestPosReceiptLogoStyle {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Shaded => write!(f, "shaded"),
            Self::Sharp => write!(f, "sharp"),
            Self::__Unknown(val) => write!(f, "{}", val),
        }
    }
}
