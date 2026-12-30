pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum LedgerActivityResourceAuthorizationMethodObject {
    #[serde(rename = "card_transaction")]
    CardTransaction,
}
impl fmt::Display for LedgerActivityResourceAuthorizationMethodObject {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            Self::CardTransaction => "card_transaction",
        };
        write!(f, "{}", s)
    }
}
