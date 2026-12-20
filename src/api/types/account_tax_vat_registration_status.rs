pub use crate::prelude::*;

/// Whether the business confirmed it is registered for VAT, GST or a similar tax. `unanswered` until someone confirms, and again after a tax ID change contradicts the answer. `null` when the account has no payments setup.
#[non_exhaustive]
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum AccountTaxVatRegistrationStatus {
    Registered,
    NotRegistered,
    Unanswered,
    /// This variant is used for forward compatibility.
    /// If the server sends a value not recognized by the current SDK version,
    /// it will be captured here with the raw string value.
    __Unknown(String),
}
impl Serialize for AccountTaxVatRegistrationStatus {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self {
            Self::Registered => serializer.serialize_str("registered"),
            Self::NotRegistered => serializer.serialize_str("not_registered"),
            Self::Unanswered => serializer.serialize_str("unanswered"),
            Self::__Unknown(val) => serializer.serialize_str(val),
        }
    }
}

impl<'de> Deserialize<'de> for AccountTaxVatRegistrationStatus {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let value = String::deserialize(deserializer)?;
        match value.as_str() {
            "registered" => Ok(Self::Registered),
            "not_registered" => Ok(Self::NotRegistered),
            "unanswered" => Ok(Self::Unanswered),
            _ => Ok(Self::__Unknown(value)),
        }
    }
}

impl fmt::Display for AccountTaxVatRegistrationStatus {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Registered => write!(f, "registered"),
            Self::NotRegistered => write!(f, "not_registered"),
            Self::Unanswered => write!(f, "unanswered"),
            Self::__Unknown(val) => write!(f, "{}", val),
        }
    }
}
