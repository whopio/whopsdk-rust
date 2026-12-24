pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct CreateAiChatMessagesRequest {
    /// The AI chat to send a message to, prefixed `aich_`.
    #[serde(default)]
    pub ai_chat_id: String,
    /// Text of the message to send to the AI agent.
    #[serde(default)]
    pub text: String,
}

impl CreateAiChatMessagesRequest {
    pub fn builder() -> CreateAiChatMessagesRequestBuilder {
        <CreateAiChatMessagesRequestBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct CreateAiChatMessagesRequestBuilder {
    ai_chat_id: Option<String>,
    text: Option<String>,
}

impl CreateAiChatMessagesRequestBuilder {
    pub fn ai_chat_id(mut self, value: impl Into<String>) -> Self {
        self.ai_chat_id = Some(value.into());
        self
    }

    pub fn text(mut self, value: impl Into<String>) -> Self {
        self.text = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`CreateAiChatMessagesRequest`].
    /// This method will fail if any of the following fields are not set:
    /// - [`ai_chat_id`](CreateAiChatMessagesRequestBuilder::ai_chat_id)
    /// - [`text`](CreateAiChatMessagesRequestBuilder::text)
    pub fn build(self) -> Result<CreateAiChatMessagesRequest, BuildError> {
        Ok(CreateAiChatMessagesRequest {
            ai_chat_id: self
                .ai_chat_id
                .ok_or_else(|| BuildError::missing_field("ai_chat_id"))?,
            text: self.text.ok_or_else(|| BuildError::missing_field("text"))?,
        })
    }
}
