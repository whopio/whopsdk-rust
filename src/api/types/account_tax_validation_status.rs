pub use crate::prelude::*;

#[non_exhaustive]
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum AccountTaxValidationStatus {
    Unverified,
    Checking,
    Verified,
    NeedsCorrection,
    /// This variant is used for forward compatibility.
    /// If the server sends a value not recognized by the current SDK version,
    /// it will be captured here with the raw string value.
    __Unknown(String),
}
impl Serialize for AccountTaxValidationStatus {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self {
            Self::Unverified => serializer.serialize_str("unverified"),
            Self::Checking => serializer.serialize_str("checking"),
            Self::Verified => serializer.serialize_str("verified"),
            Self::NeedsCorrection => serializer.serialize_str("needs_correction"),
            Self::__Unknown(val) => serializer.serialize_str(val),
        }
    }
}

impl<'de> Deserialize<'de> for AccountTaxValidationStatus {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let value = String::deserialize(deserializer)?;
        match value.as_str() {
            "unverified" => Ok(Self::Unverified),
            "checking" => Ok(Self::Checking),
            "verified" => Ok(Self::Verified),
            "needs_correction" => Ok(Self::NeedsCorrection),
            _ => Ok(Self::__Unknown(value)),
        }
    }
}

impl fmt::Display for AccountTaxValidationStatus {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Unverified => write!(f, "unverified"),
            Self::Checking => write!(f, "checking"),
            Self::Verified => write!(f, "verified"),
            Self::NeedsCorrection => write!(f, "needs_correction"),
            Self::__Unknown(val) => write!(f, "{}", val),
        }
    }
}
