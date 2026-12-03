pub use crate::prelude::*;

/// Unit for length, width, and height.
#[non_exhaustive]
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum UpdateProductsRequestDimensionsUnit {
    Mm,
    Cm,
    M,
    In,
    Ft,
    /// This variant is used for forward compatibility.
    /// If the server sends a value not recognized by the current SDK version,
    /// it will be captured here with the raw string value.
    __Unknown(String),
}
impl Serialize for UpdateProductsRequestDimensionsUnit {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self {
            Self::Mm => serializer.serialize_str("mm"),
            Self::Cm => serializer.serialize_str("cm"),
            Self::M => serializer.serialize_str("m"),
            Self::In => serializer.serialize_str("in"),
            Self::Ft => serializer.serialize_str("ft"),
            Self::__Unknown(val) => serializer.serialize_str(val),
        }
    }
}

impl<'de> Deserialize<'de> for UpdateProductsRequestDimensionsUnit {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let value = String::deserialize(deserializer)?;
        match value.as_str() {
            "mm" => Ok(Self::Mm),
            "cm" => Ok(Self::Cm),
            "m" => Ok(Self::M),
            "in" => Ok(Self::In),
            "ft" => Ok(Self::Ft),
            _ => Ok(Self::__Unknown(value)),
        }
    }
}

impl fmt::Display for UpdateProductsRequestDimensionsUnit {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Mm => write!(f, "mm"),
            Self::Cm => write!(f, "cm"),
            Self::M => write!(f, "m"),
            Self::In => write!(f, "in"),
            Self::Ft => write!(f, "ft"),
            Self::__Unknown(val) => write!(f, "{}", val),
        }
    }
}
