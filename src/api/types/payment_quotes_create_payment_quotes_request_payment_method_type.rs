pub use crate::prelude::*;

/// The kind of payment the quote prices.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum CreatePaymentQuotesRequestPaymentMethodType {
    #[serde(rename = "card_present")]
    CardPresent,
}
impl fmt::Display for CreatePaymentQuotesRequestPaymentMethodType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            Self::CardPresent => "card_present",
        };
        write!(f, "{}", s)
    }
}
