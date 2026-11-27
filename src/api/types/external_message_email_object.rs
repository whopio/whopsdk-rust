pub use crate::prelude::*;

/// Always `email_message`.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum ExternalMessageEmailObject {
    #[serde(rename = "email_message")]
    EmailMessage,
}
impl fmt::Display for ExternalMessageEmailObject {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            Self::EmailMessage => "email_message",
        };
        write!(f, "{}", s)
    }
}
