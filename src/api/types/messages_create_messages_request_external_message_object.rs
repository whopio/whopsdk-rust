pub use crate::prelude::*;

/// Always `handwritten_card`.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum CreateMessagesRequestExternalMessageObject {
    #[serde(rename = "handwritten_card")]
    HandwrittenCard,
}
impl fmt::Display for CreateMessagesRequestExternalMessageObject {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            Self::HandwrittenCard => "handwritten_card",
        };
        write!(f, "{}", s)
    }
}
