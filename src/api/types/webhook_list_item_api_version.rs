pub use crate::prelude::*;

/// The API version used to format payloads sent to this webhook endpoint.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum WebhookListItemApiVersion {
    #[serde(rename = "v1")]
    V1,
}
impl fmt::Display for WebhookListItemApiVersion {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            Self::V1 => "v1",
        };
        write!(f, "{}", s)
    }
}
