pub use crate::prelude::*;

/// What the resource is. `chat` is a channel or group chat, such as a Slack channel. The customer's messages there land in their support chat, and replies go back to it.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum MemberExternalResourceType {
    #[serde(rename = "chat")]
    Chat,
}
impl fmt::Display for MemberExternalResourceType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            Self::Chat => "chat",
        };
        write!(f, "{}", s)
    }
}
