pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(tag = "type")]
#[non_exhaustive]
pub enum MemberLastActivity {
    #[serde(rename = "event")]
    #[non_exhaustive]
    Event {
        event_name: MemberLastActivityEventEventName,
        #[serde(default)]
        id: String,
    },

    #[serde(rename = "message")]
    #[non_exhaustive]
    Message {
        #[serde(skip_serializing_if = "Option::is_none")]
        author: Option<UserSummary>,
        #[serde(default)]
        channel_id: String,
        #[serde(default)]
        created_at: String,
        #[serde(default)]
        id: String,
        #[serde(skip_serializing_if = "Option::is_none")]
        plain_content: Option<String>,
    },

    /// Catch-all variant for unrecognized discriminant values.
    /// If the server sends a discriminant not recognized by the current SDK
    /// version, the raw payload is captured here so callers can still inspect it.
    #[serde(untagged)]
    __Unknown(serde_json::Value),
}

impl MemberLastActivity {
    pub fn event(event_name: MemberLastActivityEventEventName, id: String) -> Self {
        Self::Event { event_name, id }
    }

    pub fn message(channel_id: String, created_at: String, id: String) -> Self {
        Self::Message {
            author: None,
            channel_id,
            created_at,
            id,
            plain_content: None,
        }
    }

    pub fn message_with_author(
        author: UserSummary,
        channel_id: String,
        created_at: String,
        id: String,
        plain_content: Option<String>,
    ) -> Self {
        Self::Message {
            author: Some(author),
            channel_id,
            created_at,
            id,
            plain_content,
        }
    }

    pub fn message_with_plain_content(
        author: Option<UserSummary>,
        channel_id: String,
        created_at: String,
        id: String,
        plain_content: String,
    ) -> Self {
        Self::Message {
            author,
            channel_id,
            created_at,
            id,
            plain_content: Some(plain_content),
        }
    }

    pub fn unknown(value: serde_json::Value) -> Self {
        Self::__Unknown(value)
    }
}
