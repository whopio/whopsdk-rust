pub use crate::prelude::*;

/// Who set `tax_category`. `self` means that the account set it. The account can change it. `whop` means that Whop set it. An update that sends a different category returns a `409`. `null` when `tax_category` is `null`.
#[non_exhaustive]
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum ProductTaxCategorySetBy {
    Self_,
    Whop,
    /// This variant is used for forward compatibility.
    /// If the server sends a value not recognized by the current SDK version,
    /// it will be captured here with the raw string value.
    __Unknown(String),
}
impl Serialize for ProductTaxCategorySetBy {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self {
            Self::Self_ => serializer.serialize_str("self"),
            Self::Whop => serializer.serialize_str("whop"),
            Self::__Unknown(val) => serializer.serialize_str(val),
        }
    }
}

impl<'de> Deserialize<'de> for ProductTaxCategorySetBy {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let value = String::deserialize(deserializer)?;
        match value.as_str() {
            "self" => Ok(Self::Self_),
            "whop" => Ok(Self::Whop),
            _ => Ok(Self::__Unknown(value)),
        }
    }
}

impl fmt::Display for ProductTaxCategorySetBy {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Self_ => write!(f, "self"),
            Self::Whop => write!(f, "whop"),
            Self::__Unknown(val) => write!(f, "{}", val),
        }
    }
}
