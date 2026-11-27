pub use crate::prelude::*;

#[non_exhaustive]
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum ListPaymentsRequestOrder {
    CreatedAt,
    PaidAt,
    Amount,
    Status,
    Product,
    Plan,
    Method,
    /// This variant is used for forward compatibility.
    /// If the server sends a value not recognized by the current SDK version,
    /// it will be captured here with the raw string value.
    __Unknown(String),
}
impl Serialize for ListPaymentsRequestOrder {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self {
            Self::CreatedAt => serializer.serialize_str("created_at"),
            Self::PaidAt => serializer.serialize_str("paid_at"),
            Self::Amount => serializer.serialize_str("amount"),
            Self::Status => serializer.serialize_str("status"),
            Self::Product => serializer.serialize_str("product"),
            Self::Plan => serializer.serialize_str("plan"),
            Self::Method => serializer.serialize_str("method"),
            Self::__Unknown(val) => serializer.serialize_str(val),
        }
    }
}

impl<'de> Deserialize<'de> for ListPaymentsRequestOrder {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let value = String::deserialize(deserializer)?;
        match value.as_str() {
            "created_at" => Ok(Self::CreatedAt),
            "paid_at" => Ok(Self::PaidAt),
            "amount" => Ok(Self::Amount),
            "status" => Ok(Self::Status),
            "product" => Ok(Self::Product),
            "plan" => Ok(Self::Plan),
            "method" => Ok(Self::Method),
            _ => Ok(Self::__Unknown(value)),
        }
    }
}

impl fmt::Display for ListPaymentsRequestOrder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::CreatedAt => write!(f, "created_at"),
            Self::PaidAt => write!(f, "paid_at"),
            Self::Amount => write!(f, "amount"),
            Self::Status => write!(f, "status"),
            Self::Product => write!(f, "product"),
            Self::Plan => write!(f, "plan"),
            Self::Method => write!(f, "method"),
            Self::__Unknown(val) => write!(f, "{}", val),
        }
    }
}
