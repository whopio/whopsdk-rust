pub use crate::prelude::*;

/// Only `usd`.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum UpdateAccountsRequestPaymentControlsReserveAmountCurrency {
    #[serde(rename = "usd")]
    Usd,
}
impl fmt::Display for UpdateAccountsRequestPaymentControlsReserveAmountCurrency {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            Self::Usd => "usd",
        };
        write!(f, "{}", s)
    }
}
