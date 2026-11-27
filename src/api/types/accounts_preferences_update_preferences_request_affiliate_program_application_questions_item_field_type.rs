pub use crate::prelude::*;

/// The input type of the answer. Required for a new question.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum UpdatePreferencesRequestAffiliateProgramApplicationQuestionsItemFieldType {
    #[serde(rename = "text")]
    Text,
}
impl fmt::Display for UpdatePreferencesRequestAffiliateProgramApplicationQuestionsItemFieldType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            Self::Text => "text",
        };
        write!(f, "{}", s)
    }
}
