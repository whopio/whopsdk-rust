pub use crate::prelude::*;

/// Width of the receipt paper. Pass `null` to use the width of each register's printer.
#[non_exhaustive]
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum UpdatePreferencesRequestPosReceiptPaperWidth {
    Mm58,
    Mm80,
    /// This variant is used for forward compatibility.
    /// If the server sends a value not recognized by the current SDK version,
    /// it will be captured here with the raw string value.
    __Unknown(String),
}
impl Serialize for UpdatePreferencesRequestPosReceiptPaperWidth {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self {
            Self::Mm58 => serializer.serialize_str("mm58"),
            Self::Mm80 => serializer.serialize_str("mm80"),
            Self::__Unknown(val) => serializer.serialize_str(val),
        }
    }
}

impl<'de> Deserialize<'de> for UpdatePreferencesRequestPosReceiptPaperWidth {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let value = String::deserialize(deserializer)?;
        match value.as_str() {
            "mm58" => Ok(Self::Mm58),
            "mm80" => Ok(Self::Mm80),
            _ => Ok(Self::__Unknown(value)),
        }
    }
}

impl fmt::Display for UpdatePreferencesRequestPosReceiptPaperWidth {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Mm58 => write!(f, "mm58"),
            Self::Mm80 => write!(f, "mm80"),
            Self::__Unknown(val) => write!(f, "{}", val),
        }
    }
}
