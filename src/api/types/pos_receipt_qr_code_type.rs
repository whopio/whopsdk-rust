pub use crate::prelude::*;

/// Destination of the QR code. `reviews` and `website` open the account's store page. `instagram`, `tiktok` and `x` open the profile in `value`. `custom` opens the HTTPS link in `value`.
#[non_exhaustive]
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum PosReceiptQrCodeType {
    Reviews,
    Website,
    Instagram,
    Tiktok,
    X,
    Custom,
    /// This variant is used for forward compatibility.
    /// If the server sends a value not recognized by the current SDK version,
    /// it will be captured here with the raw string value.
    __Unknown(String),
}
impl Serialize for PosReceiptQrCodeType {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self {
            Self::Reviews => serializer.serialize_str("reviews"),
            Self::Website => serializer.serialize_str("website"),
            Self::Instagram => serializer.serialize_str("instagram"),
            Self::Tiktok => serializer.serialize_str("tiktok"),
            Self::X => serializer.serialize_str("x"),
            Self::Custom => serializer.serialize_str("custom"),
            Self::__Unknown(val) => serializer.serialize_str(val),
        }
    }
}

impl<'de> Deserialize<'de> for PosReceiptQrCodeType {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let value = String::deserialize(deserializer)?;
        match value.as_str() {
            "reviews" => Ok(Self::Reviews),
            "website" => Ok(Self::Website),
            "instagram" => Ok(Self::Instagram),
            "tiktok" => Ok(Self::Tiktok),
            "x" => Ok(Self::X),
            "custom" => Ok(Self::Custom),
            _ => Ok(Self::__Unknown(value)),
        }
    }
}

impl fmt::Display for PosReceiptQrCodeType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Reviews => write!(f, "reviews"),
            Self::Website => write!(f, "website"),
            Self::Instagram => write!(f, "instagram"),
            Self::Tiktok => write!(f, "tiktok"),
            Self::X => write!(f, "x"),
            Self::Custom => write!(f, "custom"),
            Self::__Unknown(val) => write!(f, "{}", val),
        }
    }
}
