pub use crate::prelude::*;

/// Query parameters for list
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct ExternalAccountsResourcesListQueryRequest {
    /// The account the external account is connected to, prefixed `biz_`.
    #[serde(default)]
    pub account_id: String,
    /// Only list resources of this type. Optional when the account's platform has one type.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub r#type: Option<ListResourcesRequestType>,
    /// Number of results to return from the start of the range.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub first: Option<i64>,
    /// Return results after this cursor. Use `page_info.end_cursor` from the previous response to fetch the next page.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub after: Option<String>,
}

impl ExternalAccountsResourcesListQueryRequest {
    pub fn builder() -> ExternalAccountsResourcesListQueryRequestBuilder {
        <ExternalAccountsResourcesListQueryRequestBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct ExternalAccountsResourcesListQueryRequestBuilder {
    account_id: Option<String>,
    r#type: Option<ListResourcesRequestType>,
    first: Option<i64>,
    after: Option<String>,
}

impl ExternalAccountsResourcesListQueryRequestBuilder {
    pub fn account_id(mut self, value: impl Into<String>) -> Self {
        self.account_id = Some(value.into());
        self
    }

    pub fn r#type(mut self, value: ListResourcesRequestType) -> Self {
        self.r#type = Some(value);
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

    /// Consumes the builder and constructs a [`ExternalAccountsResourcesListQueryRequest`].
    /// This method will fail if any of the following fields are not set:
    /// - [`account_id`](ExternalAccountsResourcesListQueryRequestBuilder::account_id)
    pub fn build(self) -> Result<ExternalAccountsResourcesListQueryRequest, BuildError> {
        Ok(ExternalAccountsResourcesListQueryRequest {
            account_id: self
                .account_id
                .ok_or_else(|| BuildError::missing_field("account_id"))?,
            r#type: self.r#type,
            first: self.first,
            after: self.after,
        })
    }
}
