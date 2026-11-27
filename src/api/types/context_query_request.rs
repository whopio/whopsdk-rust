pub use crate::prelude::*;

/// Query parameters for context
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct ContextQueryRequest {
    /// Direct subaccount ID, prefixed biz_. Required for platform API keys. Whop sessions may omit it for a personal appeal.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub account_id: Option<String>,
}

impl ContextQueryRequest {
    pub fn builder() -> ContextQueryRequestBuilder {
        <ContextQueryRequestBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct ContextQueryRequestBuilder {
    account_id: Option<String>,
}

impl ContextQueryRequestBuilder {
    pub fn account_id(mut self, value: impl Into<String>) -> Self {
        self.account_id = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`ContextQueryRequest`].
    pub fn build(self) -> Result<ContextQueryRequest, BuildError> {
        Ok(ContextQueryRequest {
            account_id: self.account_id,
        })
    }
}
