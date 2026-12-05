pub use crate::prelude::*;

#[non_exhaustive]
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum ConfirmImportsRequestTypesItem {
    Customers,
    Products,
    Quotes,
    Invoices,
    Subscriptions,
    PaymentMethods,
    /// This variant is used for forward compatibility.
    /// If the server sends a value not recognized by the current SDK version,
    /// it will be captured here with the raw string value.
    __Unknown(String),
}
impl Serialize for ConfirmImportsRequestTypesItem {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self {
            Self::Customers => serializer.serialize_str("customers"),
            Self::Products => serializer.serialize_str("products"),
            Self::Quotes => serializer.serialize_str("quotes"),
            Self::Invoices => serializer.serialize_str("invoices"),
            Self::Subscriptions => serializer.serialize_str("subscriptions"),
            Self::PaymentMethods => serializer.serialize_str("payment_methods"),
            Self::__Unknown(val) => serializer.serialize_str(val),
        }
    }
}

impl<'de> Deserialize<'de> for ConfirmImportsRequestTypesItem {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let value = String::deserialize(deserializer)?;
        match value.as_str() {
            "customers" => Ok(Self::Customers),
            "products" => Ok(Self::Products),
            "quotes" => Ok(Self::Quotes),
            "invoices" => Ok(Self::Invoices),
            "subscriptions" => Ok(Self::Subscriptions),
            "payment_methods" => Ok(Self::PaymentMethods),
            _ => Ok(Self::__Unknown(value)),
        }
    }
}

impl fmt::Display for ConfirmImportsRequestTypesItem {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Customers => write!(f, "customers"),
            Self::Products => write!(f, "products"),
            Self::Quotes => write!(f, "quotes"),
            Self::Invoices => write!(f, "invoices"),
            Self::Subscriptions => write!(f, "subscriptions"),
            Self::PaymentMethods => write!(f, "payment_methods"),
            Self::__Unknown(val) => write!(f, "{}", val),
        }
    }
}
