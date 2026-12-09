pub use crate::prelude::*;

/// Level of the jurisdiction that charges the tax. `null` when the tax provider reports no level, or a level outside this list.
#[non_exhaustive]
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum PaymentTaxJurisdictionLevel {
    Country,
    State,
    Province,
    County,
    City,
    District,
    Special,
    /// This variant is used for forward compatibility.
    /// If the server sends a value not recognized by the current SDK version,
    /// it will be captured here with the raw string value.
    __Unknown(String),
}
impl Serialize for PaymentTaxJurisdictionLevel {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self {
            Self::Country => serializer.serialize_str("country"),
            Self::State => serializer.serialize_str("state"),
            Self::Province => serializer.serialize_str("province"),
            Self::County => serializer.serialize_str("county"),
            Self::City => serializer.serialize_str("city"),
            Self::District => serializer.serialize_str("district"),
            Self::Special => serializer.serialize_str("special"),
            Self::__Unknown(val) => serializer.serialize_str(val),
        }
    }
}

impl<'de> Deserialize<'de> for PaymentTaxJurisdictionLevel {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let value = String::deserialize(deserializer)?;
        match value.as_str() {
            "country" => Ok(Self::Country),
            "state" => Ok(Self::State),
            "province" => Ok(Self::Province),
            "county" => Ok(Self::County),
            "city" => Ok(Self::City),
            "district" => Ok(Self::District),
            "special" => Ok(Self::Special),
            _ => Ok(Self::__Unknown(value)),
        }
    }
}

impl fmt::Display for PaymentTaxJurisdictionLevel {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Country => write!(f, "country"),
            Self::State => write!(f, "state"),
            Self::Province => write!(f, "province"),
            Self::County => write!(f, "county"),
            Self::City => write!(f, "city"),
            Self::District => write!(f, "district"),
            Self::Special => write!(f, "special"),
            Self::__Unknown(val) => write!(f, "{}", val),
        }
    }
}
