pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum ListResourcesRequestType {
    #[serde(rename = "chat")]
    Chat,
}
impl fmt::Display for ListResourcesRequestType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            Self::Chat => "chat",
        };
        write!(f, "{}", s)
    }
}
