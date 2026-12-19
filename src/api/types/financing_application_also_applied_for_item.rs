pub use crate::prelude::*;

/// Other features this application also applies for. They are reviewed with it. `paypal` is PayPal payments through Whop. `checkout_limit` is a higher maximum price per checkout. Present on individual application responses.
#[non_exhaustive]
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum FinancingApplicationAlsoAppliedForItem {
    Paypal,
    CheckoutLimit,
    /// This variant is used for forward compatibility.
    /// If the server sends a value not recognized by the current SDK version,
    /// it will be captured here with the raw string value.
    __Unknown(String),
}
impl Serialize for FinancingApplicationAlsoAppliedForItem {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self {
            Self::Paypal => serializer.serialize_str("paypal"),
            Self::CheckoutLimit => serializer.serialize_str("checkout_limit"),
            Self::__Unknown(val) => serializer.serialize_str(val),
        }
    }
}

impl<'de> Deserialize<'de> for FinancingApplicationAlsoAppliedForItem {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let value = String::deserialize(deserializer)?;
        match value.as_str() {
            "paypal" => Ok(Self::Paypal),
            "checkout_limit" => Ok(Self::CheckoutLimit),
            _ => Ok(Self::__Unknown(value)),
        }
    }
}

impl fmt::Display for FinancingApplicationAlsoAppliedForItem {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Paypal => write!(f, "paypal"),
            Self::CheckoutLimit => write!(f, "checkout_limit"),
            Self::__Unknown(val) => write!(f, "{}", val),
        }
    }
}
