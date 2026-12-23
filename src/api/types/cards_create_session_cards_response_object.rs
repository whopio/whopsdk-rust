pub use crate::prelude::*;

/// The type of this object. Always `card_session`.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum CreateSessionCardsResponseObject {
    #[serde(rename = "card_session")]
    CardSession,
}
impl fmt::Display for CreateSessionCardsResponseObject {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            Self::CardSession => "card_session",
        };
        write!(f, "{}", s)
    }
}
