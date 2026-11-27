pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct LivestreamRecapMessage {
    /// Message text, with whitespace collapsed and cut to at most 280 characters.
    #[serde(default)]
    pub content: String,
    /// ID of the chat message.
    #[serde(default)]
    pub id: String,
    /// Display name of the person who sent the message. `null` when their account no longer exists.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub user_name: Option<String>,
}

impl LivestreamRecapMessage {
    pub fn builder() -> LivestreamRecapMessageBuilder {
        <LivestreamRecapMessageBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct LivestreamRecapMessageBuilder {
    content: Option<String>,
    id: Option<String>,
    user_name: Option<String>,
}

impl LivestreamRecapMessageBuilder {
    pub fn content(mut self, value: impl Into<String>) -> Self {
        self.content = Some(value.into());
        self
    }

    pub fn id(mut self, value: impl Into<String>) -> Self {
        self.id = Some(value.into());
        self
    }

    pub fn user_name(mut self, value: impl Into<String>) -> Self {
        self.user_name = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`LivestreamRecapMessage`].
    /// This method will fail if any of the following fields are not set:
    /// - [`content`](LivestreamRecapMessageBuilder::content)
    /// - [`id`](LivestreamRecapMessageBuilder::id)
    pub fn build(self) -> Result<LivestreamRecapMessage, BuildError> {
        Ok(LivestreamRecapMessage {
            content: self
                .content
                .ok_or_else(|| BuildError::missing_field("content"))?,
            id: self.id.ok_or_else(|| BuildError::missing_field("id"))?,
            user_name: self.user_name,
        })
    }
}
