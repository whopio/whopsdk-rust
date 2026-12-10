pub use crate::prelude::*;

/// The merchant of record for the account's payments. `whop` means Whop is the merchant of record and the account can switch. `null` means Whop is the merchant of record and the account cannot switch. `pending` means the account switched and waits for approval. Checkout takes no payments until then. `required_actions` lists what the account must answer, or says that it was not approved. `rejected` means the payment provider declined the account. Checkout takes no payments. Contact support. `account` means the account is the merchant of record. Switch with `merchant_of_record` on `PATCH /accounts/{id}/preferences`. Whop sends `account.updated` when this value changes.
#[non_exhaustive]
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum AccountMerchantOfRecord {
    Whop,
    Pending,
    Rejected,
    Account,
    /// This variant is used for forward compatibility.
    /// If the server sends a value not recognized by the current SDK version,
    /// it will be captured here with the raw string value.
    __Unknown(String),
}
impl Serialize for AccountMerchantOfRecord {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self {
            Self::Whop => serializer.serialize_str("whop"),
            Self::Pending => serializer.serialize_str("pending"),
            Self::Rejected => serializer.serialize_str("rejected"),
            Self::Account => serializer.serialize_str("account"),
            Self::__Unknown(val) => serializer.serialize_str(val),
        }
    }
}

impl<'de> Deserialize<'de> for AccountMerchantOfRecord {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let value = String::deserialize(deserializer)?;
        match value.as_str() {
            "whop" => Ok(Self::Whop),
            "pending" => Ok(Self::Pending),
            "rejected" => Ok(Self::Rejected),
            "account" => Ok(Self::Account),
            _ => Ok(Self::__Unknown(value)),
        }
    }
}

impl fmt::Display for AccountMerchantOfRecord {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Whop => write!(f, "whop"),
            Self::Pending => write!(f, "pending"),
            Self::Rejected => write!(f, "rejected"),
            Self::Account => write!(f, "account"),
            Self::__Unknown(val) => write!(f, "{}", val),
        }
    }
}
