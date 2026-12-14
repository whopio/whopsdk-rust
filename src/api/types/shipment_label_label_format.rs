pub use crate::prelude::*;

/// The file format of the label at `label_url`. `null` for an external label and until purchased.
#[non_exhaustive]
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum ShipmentLabelLabelFormat {
    Pdf,
    Png,
    /// This variant is used for forward compatibility.
    /// If the server sends a value not recognized by the current SDK version,
    /// it will be captured here with the raw string value.
    __Unknown(String),
}
impl Serialize for ShipmentLabelLabelFormat {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self {
            Self::Pdf => serializer.serialize_str("pdf"),
            Self::Png => serializer.serialize_str("png"),
            Self::__Unknown(val) => serializer.serialize_str(val),
        }
    }
}

impl<'de> Deserialize<'de> for ShipmentLabelLabelFormat {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let value = String::deserialize(deserializer)?;
        match value.as_str() {
            "pdf" => Ok(Self::Pdf),
            "png" => Ok(Self::Png),
            _ => Ok(Self::__Unknown(value)),
        }
    }
}

impl fmt::Display for ShipmentLabelLabelFormat {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Pdf => write!(f, "pdf"),
            Self::Png => write!(f, "png"),
            Self::__Unknown(val) => write!(f, "{}", val),
        }
    }
}
