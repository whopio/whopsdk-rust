pub use crate::prelude::*;

/// The kind of payment method; the member named after it carries the credential.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum CreateDirectRequestPaymentMethodType2 {
    #[serde(rename = "card")]
    Card,
}
impl fmt::Display for CreateDirectRequestPaymentMethodType2 {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            Self::Card => "card",
        };
        write!(f, "{}", s)
    }
}
