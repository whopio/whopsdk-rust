pub use crate::prelude::*;

/// What the resource is. `chat` is a channel or group chat, such as a Slack channel.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum ExternalAccountResourceType {
    #[serde(rename = "chat")]
    Chat,
}
impl fmt::Display for ExternalAccountResourceType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            Self::Chat => "chat",
        };
        write!(f, "{}", s)
    }
}
