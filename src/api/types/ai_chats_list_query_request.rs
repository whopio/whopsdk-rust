pub use crate::prelude::*;

/// Query parameters for list
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct AiChatsListQueryRequest {
    /// Number of results to return from the start of the range.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub first: Option<i64>,
    /// Return results after this cursor. Use `page_info.end_cursor` from the previous response to fetch the next page.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub after: Option<String>,
    /// Number of results to return from the end of the range.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub last: Option<i64>,
    /// Return results before this cursor. Use `page_info.start_cursor` from the previous response to fetch the previous page.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub before: Option<String>,
    /// Only return chats handled by this agent.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub agent_identifier: Option<AiChatAgentIdentifiers>,
    /// Only return chats associated with this business account.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub account_id: Option<String>,
    /// When true, returns only chats with an active cron schedule
    #[serde(skip_serializing_if = "Option::is_none")]
    pub only_active_crons: Option<bool>,
}

impl AiChatsListQueryRequest {
    pub fn builder() -> AiChatsListQueryRequestBuilder {
        <AiChatsListQueryRequestBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct AiChatsListQueryRequestBuilder {
    first: Option<i64>,
    after: Option<String>,
    last: Option<i64>,
    before: Option<String>,
    agent_identifier: Option<AiChatAgentIdentifiers>,
    account_id: Option<String>,
    only_active_crons: Option<bool>,
}

impl AiChatsListQueryRequestBuilder {
    pub fn first(mut self, value: i64) -> Self {
        self.first = Some(value);
        self
    }

    pub fn after(mut self, value: impl Into<String>) -> Self {
        self.after = Some(value.into());
        self
    }

    pub fn last(mut self, value: i64) -> Self {
        self.last = Some(value);
        self
    }

    pub fn before(mut self, value: impl Into<String>) -> Self {
        self.before = Some(value.into());
        self
    }

    pub fn agent_identifier(mut self, value: AiChatAgentIdentifiers) -> Self {
        self.agent_identifier = Some(value);
        self
    }

    pub fn account_id(mut self, value: impl Into<String>) -> Self {
        self.account_id = Some(value.into());
        self
    }

    pub fn only_active_crons(mut self, value: bool) -> Self {
        self.only_active_crons = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`AiChatsListQueryRequest`].
    pub fn build(self) -> Result<AiChatsListQueryRequest, BuildError> {
        Ok(AiChatsListQueryRequest {
            first: self.first,
            after: self.after,
            last: self.last,
            before: self.before,
            agent_identifier: self.agent_identifier,
            account_id: self.account_id,
            only_active_crons: self.only_active_crons,
        })
    }
}
