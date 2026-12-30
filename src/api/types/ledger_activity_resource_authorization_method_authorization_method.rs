pub use crate::prelude::*;

/// How the card was used. `presentment` is a normal purchase at a staffed terminal. `ecommerce` is online and `moto` is by mail or phone. Null for other methods. Null when the caller cannot read this card. Reading it needs the payout:account:read scope, and a caller limited to their own cards cannot read other cards.
#[non_exhaustive]
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum LedgerActivityResourceAuthorizationMethodAuthorizationMethod {
    Ecommerce,
    Presentment,
    Moto,
    UnattendedTerminal,
    Verification,
    /// This variant is used for forward compatibility.
    /// If the server sends a value not recognized by the current SDK version,
    /// it will be captured here with the raw string value.
    __Unknown(String),
}
impl Serialize for LedgerActivityResourceAuthorizationMethodAuthorizationMethod {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self {
            Self::Ecommerce => serializer.serialize_str("ecommerce"),
            Self::Presentment => serializer.serialize_str("presentment"),
            Self::Moto => serializer.serialize_str("moto"),
            Self::UnattendedTerminal => serializer.serialize_str("unattended_terminal"),
            Self::Verification => serializer.serialize_str("verification"),
            Self::__Unknown(val) => serializer.serialize_str(val),
        }
    }
}

impl<'de> Deserialize<'de> for LedgerActivityResourceAuthorizationMethodAuthorizationMethod {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let value = String::deserialize(deserializer)?;
        match value.as_str() {
            "ecommerce" => Ok(Self::Ecommerce),
            "presentment" => Ok(Self::Presentment),
            "moto" => Ok(Self::Moto),
            "unattended_terminal" => Ok(Self::UnattendedTerminal),
            "verification" => Ok(Self::Verification),
            _ => Ok(Self::__Unknown(value)),
        }
    }
}

impl fmt::Display for LedgerActivityResourceAuthorizationMethodAuthorizationMethod {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Ecommerce => write!(f, "ecommerce"),
            Self::Presentment => write!(f, "presentment"),
            Self::Moto => write!(f, "moto"),
            Self::UnattendedTerminal => write!(f, "unattended_terminal"),
            Self::Verification => write!(f, "verification"),
            Self::__Unknown(val) => write!(f, "{}", val),
        }
    }
}
