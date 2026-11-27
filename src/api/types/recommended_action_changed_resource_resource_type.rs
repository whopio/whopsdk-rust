pub use crate::prelude::*;

/// Type of the resource. New types can be added, so skip an entry whose `resource_type` you do not know.
#[non_exhaustive]
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum RecommendedActionChangedResourceResourceType {
    Variant,
    PromoCode,
    /// This variant is used for forward compatibility.
    /// If the server sends a value not recognized by the current SDK version,
    /// it will be captured here with the raw string value.
    __Unknown(String),
}
impl Serialize for RecommendedActionChangedResourceResourceType {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self {
            Self::Variant => serializer.serialize_str("variant"),
            Self::PromoCode => serializer.serialize_str("promo_code"),
            Self::__Unknown(val) => serializer.serialize_str(val),
        }
    }
}

impl<'de> Deserialize<'de> for RecommendedActionChangedResourceResourceType {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let value = String::deserialize(deserializer)?;
        match value.as_str() {
            "variant" => Ok(Self::Variant),
            "promo_code" => Ok(Self::PromoCode),
            _ => Ok(Self::__Unknown(value)),
        }
    }
}

impl fmt::Display for RecommendedActionChangedResourceResourceType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Variant => write!(f, "variant"),
            Self::PromoCode => write!(f, "promo_code"),
            Self::__Unknown(val) => write!(f, "{}", val),
        }
    }
}
