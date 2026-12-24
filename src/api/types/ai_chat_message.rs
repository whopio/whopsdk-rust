pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct AiChatMessage {
    /// ID of the AI chat that the message belongs to, prefixed `aich_`.
    #[serde(default)]
    pub ai_chat_id: String,
    /// When the message was sent, as an ISO 8601 timestamp.
    #[serde(default)]
    pub created_at: String,
    /// ID of the message, prefixed `msg_`.
    #[serde(default)]
    pub id: String,
    /// Who sent the message.
    pub role: AiChatMessageRole,
    /// Text of the message. `null` when the message has no text.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub text: Option<String>,
}

impl AiChatMessage {
    pub fn builder() -> AiChatMessageBuilder {
        <AiChatMessageBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct AiChatMessageBuilder {
    ai_chat_id: Option<String>,
    created_at: Option<String>,
    id: Option<String>,
    role: Option<AiChatMessageRole>,
    text: Option<String>,
}

impl AiChatMessageBuilder {
    pub fn ai_chat_id(mut self, value: impl Into<String>) -> Self {
        self.ai_chat_id = Some(value.into());
        self
    }

    pub fn created_at(mut self, value: impl Into<String>) -> Self {
        self.created_at = Some(value.into());
        self
    }

    pub fn id(mut self, value: impl Into<String>) -> Self {
        self.id = Some(value.into());
        self
    }

    pub fn role(mut self, value: AiChatMessageRole) -> Self {
        self.role = Some(value);
        self
    }

    pub fn text(mut self, value: impl Into<String>) -> Self {
        self.text = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`AiChatMessage`].
    /// This method will fail if any of the following fields are not set:
    /// - [`ai_chat_id`](AiChatMessageBuilder::ai_chat_id)
    /// - [`created_at`](AiChatMessageBuilder::created_at)
    /// - [`id`](AiChatMessageBuilder::id)
    /// - [`role`](AiChatMessageBuilder::role)
    pub fn build(self) -> Result<AiChatMessage, BuildError> {
        Ok(AiChatMessage {
            ai_chat_id: self
                .ai_chat_id
                .ok_or_else(|| BuildError::missing_field("ai_chat_id"))?,
            created_at: self
                .created_at
                .ok_or_else(|| BuildError::missing_field("created_at"))?,
            id: self.id.ok_or_else(|| BuildError::missing_field("id"))?,
            role: self.role.ok_or_else(|| BuildError::missing_field("role"))?,
            text: self.text,
        })
    }
}
