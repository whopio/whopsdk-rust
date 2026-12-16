pub use crate::prelude::*;

/// Bank account currency to set up for the destination. A USD account is always set up. Pass `cad` or `mxn` once to also set up an account in that currency. After that, every request returns the details of all set-up currencies.
#[non_exhaustive]
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum CreateDepositsRequestCurrency {
    Usd,
    Cad,
    Mxn,
    /// This variant is used for forward compatibility.
    /// If the server sends a value not recognized by the current SDK version,
    /// it will be captured here with the raw string value.
    __Unknown(String),
}
impl Serialize for CreateDepositsRequestCurrency {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self {
            Self::Usd => serializer.serialize_str("usd"),
            Self::Cad => serializer.serialize_str("cad"),
            Self::Mxn => serializer.serialize_str("mxn"),
            Self::__Unknown(val) => serializer.serialize_str(val),
        }
    }
}

impl<'de> Deserialize<'de> for CreateDepositsRequestCurrency {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let value = String::deserialize(deserializer)?;
        match value.as_str() {
            "usd" => Ok(Self::Usd),
            "cad" => Ok(Self::Cad),
            "mxn" => Ok(Self::Mxn),
            _ => Ok(Self::__Unknown(value)),
        }
    }
}

impl fmt::Display for CreateDepositsRequestCurrency {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Usd => write!(f, "usd"),
            Self::Cad => write!(f, "cad"),
            Self::Mxn => write!(f, "mxn"),
            Self::__Unknown(val) => write!(f, "{}", val),
        }
    }
}
