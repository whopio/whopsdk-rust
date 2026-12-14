pub use crate::prelude::*;

#[non_exhaustive]
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum CreateQuoteShipmentsRequestParcelDimensionUnit {
    In,
    Cm,
    /// This variant is used for forward compatibility.
    /// If the server sends a value not recognized by the current SDK version,
    /// it will be captured here with the raw string value.
    __Unknown(String),
}
impl Serialize for CreateQuoteShipmentsRequestParcelDimensionUnit {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self {
            Self::In => serializer.serialize_str("in"),
            Self::Cm => serializer.serialize_str("cm"),
            Self::__Unknown(val) => serializer.serialize_str(val),
        }
    }
}

impl<'de> Deserialize<'de> for CreateQuoteShipmentsRequestParcelDimensionUnit {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let value = String::deserialize(deserializer)?;
        match value.as_str() {
            "in" => Ok(Self::In),
            "cm" => Ok(Self::Cm),
            _ => Ok(Self::__Unknown(value)),
        }
    }
}

impl fmt::Display for CreateQuoteShipmentsRequestParcelDimensionUnit {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::In => write!(f, "in"),
            Self::Cm => write!(f, "cm"),
            Self::__Unknown(val) => write!(f, "{}", val),
        }
    }
}
