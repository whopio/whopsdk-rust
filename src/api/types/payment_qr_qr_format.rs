pub use crate::prelude::*;

/// How to show `qr_code`. `text` means draw a QR code from it. `png_base64` means it is a base64-encoded PNG image. Show it as it is. Present whenever `qr_code` is.
#[non_exhaustive]
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum PaymentQrQrFormat {
    Text,
    PngBase64,
    /// This variant is used for forward compatibility.
    /// If the server sends a value not recognized by the current SDK version,
    /// it will be captured here with the raw string value.
    __Unknown(String),
}
impl Serialize for PaymentQrQrFormat {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self {
            Self::Text => serializer.serialize_str("text"),
            Self::PngBase64 => serializer.serialize_str("png_base64"),
            Self::__Unknown(val) => serializer.serialize_str(val),
        }
    }
}

impl<'de> Deserialize<'de> for PaymentQrQrFormat {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let value = String::deserialize(deserializer)?;
        match value.as_str() {
            "text" => Ok(Self::Text),
            "png_base64" => Ok(Self::PngBase64),
            _ => Ok(Self::__Unknown(value)),
        }
    }
}

impl fmt::Display for PaymentQrQrFormat {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Text => write!(f, "text"),
            Self::PngBase64 => write!(f, "png_base64"),
            Self::__Unknown(val) => write!(f, "{}", val),
        }
    }
}
