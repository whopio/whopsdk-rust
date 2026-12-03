pub use crate::prelude::*;

/// Query parameters for search
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct MessagesSearchQueryRequest {
    /// Channel kinds to search. Required unless `channel_id` or `experience_id` identifies the kind. `private` includes direct messages and groups. `community` includes chats.
    #[serde(default)]
    pub kind: Vec<Option<SearchMessagesRequestKindItem>>,
    /// Text to search for. Omit to filter accessible messages.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub query: Option<String>,
    /// Account ID, prefixed `biz_`. Limits chat messages and direct messages to this account.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub account_id: Option<String>,
    /// Experience ID, prefixed `exp_`. Limits messages to this experience and excludes direct messages.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub experience_id: Option<String>,
    /// Channel ID. Search messages in this channel only.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub channel_id: Option<String>,
    /// User ID of the message author, prefixed `user_`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub author_user_id: Option<String>,
    /// Return messages that mention any of these user IDs.
    #[serde(default)]
    pub mentioned_user_ids: Vec<Option<String>>,
    /// Return messages with any of these attachment or content types.
    #[serde(default)]
    pub content_types: Vec<Option<SearchMessagesRequestContentTypesItem>>,
    /// Filter messages by whether they are pinned.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub pinned: Option<bool>,
    /// Message type to search. System messages are excluded from search.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub message_type: Option<SearchMessagesRequestMessageType>,
    /// Return messages created after this ISO 8601 timestamp.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub created_after: Option<String>,
    /// Return messages created before this ISO 8601 timestamp.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub created_before: Option<String>,
    /// How to sort messages.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub order: Option<SearchMessagesRequestOrder>,
    /// Sort direction.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub direction: Option<SearchMessagesRequestDirection>,
    /// Number of results to return from the start of the range.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub first: Option<i64>,
    /// Return results after this cursor. Use `page_info.end_cursor` from the previous response to fetch the next page.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub after: Option<String>,
}

impl MessagesSearchQueryRequest {
    pub fn builder() -> MessagesSearchQueryRequestBuilder {
        <MessagesSearchQueryRequestBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct MessagesSearchQueryRequestBuilder {
    kind: Option<Vec<Option<SearchMessagesRequestKindItem>>>,
    query: Option<String>,
    account_id: Option<String>,
    experience_id: Option<String>,
    channel_id: Option<String>,
    author_user_id: Option<String>,
    mentioned_user_ids: Option<Vec<Option<String>>>,
    content_types: Option<Vec<Option<SearchMessagesRequestContentTypesItem>>>,
    pinned: Option<bool>,
    message_type: Option<SearchMessagesRequestMessageType>,
    created_after: Option<String>,
    created_before: Option<String>,
    order: Option<SearchMessagesRequestOrder>,
    direction: Option<SearchMessagesRequestDirection>,
    first: Option<i64>,
    after: Option<String>,
}

impl MessagesSearchQueryRequestBuilder {
    pub fn kind(mut self, value: Vec<Option<SearchMessagesRequestKindItem>>) -> Self {
        self.kind = Some(value);
        self
    }

    pub fn query(mut self, value: impl Into<String>) -> Self {
        self.query = Some(value.into());
        self
    }

    pub fn account_id(mut self, value: impl Into<String>) -> Self {
        self.account_id = Some(value.into());
        self
    }

    pub fn experience_id(mut self, value: impl Into<String>) -> Self {
        self.experience_id = Some(value.into());
        self
    }

    pub fn channel_id(mut self, value: impl Into<String>) -> Self {
        self.channel_id = Some(value.into());
        self
    }

    pub fn author_user_id(mut self, value: impl Into<String>) -> Self {
        self.author_user_id = Some(value.into());
        self
    }

    pub fn mentioned_user_ids(mut self, value: Vec<Option<String>>) -> Self {
        self.mentioned_user_ids = Some(value);
        self
    }

    pub fn content_types(
        mut self,
        value: Vec<Option<SearchMessagesRequestContentTypesItem>>,
    ) -> Self {
        self.content_types = Some(value);
        self
    }

    pub fn pinned(mut self, value: bool) -> Self {
        self.pinned = Some(value);
        self
    }

    pub fn message_type(mut self, value: SearchMessagesRequestMessageType) -> Self {
        self.message_type = Some(value);
        self
    }

    pub fn created_after(mut self, value: impl Into<String>) -> Self {
        self.created_after = Some(value.into());
        self
    }

    pub fn created_before(mut self, value: impl Into<String>) -> Self {
        self.created_before = Some(value.into());
        self
    }

    pub fn order(mut self, value: SearchMessagesRequestOrder) -> Self {
        self.order = Some(value);
        self
    }

    pub fn direction(mut self, value: SearchMessagesRequestDirection) -> Self {
        self.direction = Some(value);
        self
    }

    pub fn first(mut self, value: i64) -> Self {
        self.first = Some(value);
        self
    }

    pub fn after(mut self, value: impl Into<String>) -> Self {
        self.after = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`MessagesSearchQueryRequest`].
    /// This method will fail if any of the following fields are not set:
    /// - [`kind`](MessagesSearchQueryRequestBuilder::kind)
    /// - [`mentioned_user_ids`](MessagesSearchQueryRequestBuilder::mentioned_user_ids)
    /// - [`content_types`](MessagesSearchQueryRequestBuilder::content_types)
    pub fn build(self) -> Result<MessagesSearchQueryRequest, BuildError> {
        Ok(MessagesSearchQueryRequest {
            kind: self.kind.ok_or_else(|| BuildError::missing_field("kind"))?,
            query: self.query,
            account_id: self.account_id,
            experience_id: self.experience_id,
            channel_id: self.channel_id,
            author_user_id: self.author_user_id,
            mentioned_user_ids: self
                .mentioned_user_ids
                .ok_or_else(|| BuildError::missing_field("mentioned_user_ids"))?,
            content_types: self
                .content_types
                .ok_or_else(|| BuildError::missing_field("content_types"))?,
            pinned: self.pinned,
            message_type: self.message_type,
            created_after: self.created_after,
            created_before: self.created_before,
            order: self.order,
            direction: self.direction,
            first: self.first,
            after: self.after,
        })
    }
}
