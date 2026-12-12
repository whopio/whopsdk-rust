pub use crate::prelude::*;

/// `chat` is a Slack channel.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum UpdateMembersRequestExternalResourcesItemType {
    #[serde(rename = "chat")]
    Chat,
}
impl fmt::Display for UpdateMembersRequestExternalResourcesItemType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            Self::Chat => "chat",
        };
        write!(f, "{}", s)
    }
}
