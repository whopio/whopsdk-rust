pub use crate::prelude::*;

#[non_exhaustive]
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum PartnerRevenueLinesReportsRequestOrder {
    Commission,
    Paid,
    /// This variant is used for forward compatibility.
    /// If the server sends a value not recognized by the current SDK version,
    /// it will be captured here with the raw string value.
    __Unknown(String),
}
impl Serialize for PartnerRevenueLinesReportsRequestOrder {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self {
            Self::Commission => serializer.serialize_str("commission"),
            Self::Paid => serializer.serialize_str("paid"),
            Self::__Unknown(val) => serializer.serialize_str(val),
        }
    }
}

impl<'de> Deserialize<'de> for PartnerRevenueLinesReportsRequestOrder {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let value = String::deserialize(deserializer)?;
        match value.as_str() {
            "commission" => Ok(Self::Commission),
            "paid" => Ok(Self::Paid),
            _ => Ok(Self::__Unknown(value)),
        }
    }
}

impl fmt::Display for PartnerRevenueLinesReportsRequestOrder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Commission => write!(f, "commission"),
            Self::Paid => write!(f, "paid"),
            Self::__Unknown(val) => write!(f, "{}", val),
        }
    }
}
