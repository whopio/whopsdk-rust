pub use crate::prelude::*;

#[non_exhaustive]
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum CreateQuoteShipmentsRequestParcelWeightUnit {
    Oz,
    Lb,
    G,
    Kg,
    /// This variant is used for forward compatibility.
    /// If the server sends a value not recognized by the current SDK version,
    /// it will be captured here with the raw string value.
    __Unknown(String),
}
impl Serialize for CreateQuoteShipmentsRequestParcelWeightUnit {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self {
            Self::Oz => serializer.serialize_str("oz"),
            Self::Lb => serializer.serialize_str("lb"),
            Self::G => serializer.serialize_str("g"),
            Self::Kg => serializer.serialize_str("kg"),
            Self::__Unknown(val) => serializer.serialize_str(val),
        }
    }
}

impl<'de> Deserialize<'de> for CreateQuoteShipmentsRequestParcelWeightUnit {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let value = String::deserialize(deserializer)?;
        match value.as_str() {
            "oz" => Ok(Self::Oz),
            "lb" => Ok(Self::Lb),
            "g" => Ok(Self::G),
            "kg" => Ok(Self::Kg),
            _ => Ok(Self::__Unknown(value)),
        }
    }
}

impl fmt::Display for CreateQuoteShipmentsRequestParcelWeightUnit {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Oz => write!(f, "oz"),
            Self::Lb => write!(f, "lb"),
            Self::G => write!(f, "g"),
            Self::Kg => write!(f, "kg"),
            Self::__Unknown(val) => write!(f, "{}", val),
        }
    }
}
