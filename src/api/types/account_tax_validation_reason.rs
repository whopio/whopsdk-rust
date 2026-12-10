pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum AccountTaxValidationReason {
    #[serde(rename = "invalid_format")]
    InvalidFormat,
}
impl fmt::Display for AccountTaxValidationReason {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            Self::InvalidFormat => "invalid_format",
        };
        write!(f, "{}", s)
    }
}
