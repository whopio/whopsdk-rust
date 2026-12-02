pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum CreateCardPresentSessionPaymentMethodTypesResponseType {
    #[serde(rename = "card_present")]
    CardPresent,
}
impl fmt::Display for CreateCardPresentSessionPaymentMethodTypesResponseType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            Self::CardPresent => "card_present",
        };
        write!(f, "{}", s)
    }
}
