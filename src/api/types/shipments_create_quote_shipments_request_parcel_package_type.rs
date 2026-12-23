pub use crate::prelude::*;

/// Defaults to `box`. A `poly_mailer` needs no `height`.
#[non_exhaustive]
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum CreateQuoteShipmentsRequestParcelPackageType {
    Box_,
    PolyMailer,
    /// This variant is used for forward compatibility.
    /// If the server sends a value not recognized by the current SDK version,
    /// it will be captured here with the raw string value.
    __Unknown(String),
}
impl Serialize for CreateQuoteShipmentsRequestParcelPackageType {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self {
            Self::Box_ => serializer.serialize_str("box"),
            Self::PolyMailer => serializer.serialize_str("poly_mailer"),
            Self::__Unknown(val) => serializer.serialize_str(val),
        }
    }
}

impl<'de> Deserialize<'de> for CreateQuoteShipmentsRequestParcelPackageType {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let value = String::deserialize(deserializer)?;
        match value.as_str() {
            "box" => Ok(Self::Box_),
            "poly_mailer" => Ok(Self::PolyMailer),
            _ => Ok(Self::__Unknown(value)),
        }
    }
}

impl fmt::Display for CreateQuoteShipmentsRequestParcelPackageType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Box_ => write!(f, "box"),
            Self::PolyMailer => write!(f, "poly_mailer"),
            Self::__Unknown(val) => write!(f, "{}", val),
        }
    }
}
