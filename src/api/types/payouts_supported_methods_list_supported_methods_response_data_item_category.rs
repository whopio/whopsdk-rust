pub use crate::prelude::*;

/// Category of the payout route that this method belongs to. Set only when `generic_only` is true and this country lists methods by payout route. `null` for every other method.
#[non_exhaustive]
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum ListSupportedMethodsResponseDataItemCategory {
    BankDeposit,
    Crypto,
    PaymentApp,
    /// This variant is used for forward compatibility.
    /// If the server sends a value not recognized by the current SDK version,
    /// it will be captured here with the raw string value.
    __Unknown(String),
}
impl Serialize for ListSupportedMethodsResponseDataItemCategory {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self {
            Self::BankDeposit => serializer.serialize_str("bank_deposit"),
            Self::Crypto => serializer.serialize_str("crypto"),
            Self::PaymentApp => serializer.serialize_str("payment_app"),
            Self::__Unknown(val) => serializer.serialize_str(val),
        }
    }
}

impl<'de> Deserialize<'de> for ListSupportedMethodsResponseDataItemCategory {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let value = String::deserialize(deserializer)?;
        match value.as_str() {
            "bank_deposit" => Ok(Self::BankDeposit),
            "crypto" => Ok(Self::Crypto),
            "payment_app" => Ok(Self::PaymentApp),
            _ => Ok(Self::__Unknown(value)),
        }
    }
}

impl fmt::Display for ListSupportedMethodsResponseDataItemCategory {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::BankDeposit => write!(f, "bank_deposit"),
            Self::Crypto => write!(f, "crypto"),
            Self::PaymentApp => write!(f, "payment_app"),
            Self::__Unknown(val) => write!(f, "{}", val),
        }
    }
}
