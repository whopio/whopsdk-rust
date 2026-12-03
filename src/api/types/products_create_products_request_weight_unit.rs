pub use crate::prelude::*;

/// Unit of weight.
#[non_exhaustive]
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum CreateProductsRequestWeightUnit {
    G,
    Kg,
    Oz,
    Lb,
    /// This variant is used for forward compatibility.
    /// If the server sends a value not recognized by the current SDK version,
    /// it will be captured here with the raw string value.
    __Unknown(String),
}
impl Serialize for CreateProductsRequestWeightUnit {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self {
            Self::G => serializer.serialize_str("g"),
            Self::Kg => serializer.serialize_str("kg"),
            Self::Oz => serializer.serialize_str("oz"),
            Self::Lb => serializer.serialize_str("lb"),
            Self::__Unknown(val) => serializer.serialize_str(val),
        }
    }
}

impl<'de> Deserialize<'de> for CreateProductsRequestWeightUnit {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let value = String::deserialize(deserializer)?;
        match value.as_str() {
            "g" => Ok(Self::G),
            "kg" => Ok(Self::Kg),
            "oz" => Ok(Self::Oz),
            "lb" => Ok(Self::Lb),
            _ => Ok(Self::__Unknown(value)),
        }
    }
}

impl fmt::Display for CreateProductsRequestWeightUnit {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::G => write!(f, "g"),
            Self::Kg => write!(f, "kg"),
            Self::Oz => write!(f, "oz"),
            Self::Lb => write!(f, "lb"),
            Self::__Unknown(val) => write!(f, "{}", val),
        }
    }
}
