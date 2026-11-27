pub use crate::prelude::*;

/// The input type of the answer.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum AccountAffiliateProgramQuestionFieldType {
    #[serde(rename = "text")]
    Text,
}
impl fmt::Display for AccountAffiliateProgramQuestionFieldType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            Self::Text => "text",
        };
        write!(f, "{}", s)
    }
}
