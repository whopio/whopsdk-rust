pub use crate::prelude::*;

/// Query parameters for list
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct AiChatMessagesListQueryRequest {
    /// The AI chat to list messages for, prefixed `aich_`.
    #[serde(default)]
    pub ai_chat_id: String,
}

impl AiChatMessagesListQueryRequest {
    pub fn builder() -> AiChatMessagesListQueryRequestBuilder {
        <AiChatMessagesListQueryRequestBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct AiChatMessagesListQueryRequestBuilder {
    ai_chat_id: Option<String>,
}

impl AiChatMessagesListQueryRequestBuilder {
    pub fn ai_chat_id(mut self, value: impl Into<String>) -> Self {
        self.ai_chat_id = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`AiChatMessagesListQueryRequest`].
    /// This method will fail if any of the following fields are not set:
    /// - [`ai_chat_id`](AiChatMessagesListQueryRequestBuilder::ai_chat_id)
    pub fn build(self) -> Result<AiChatMessagesListQueryRequest, BuildError> {
        Ok(AiChatMessagesListQueryRequest {
            ai_chat_id: self
                .ai_chat_id
                .ok_or_else(|| BuildError::missing_field("ai_chat_id"))?,
        })
    }
}
