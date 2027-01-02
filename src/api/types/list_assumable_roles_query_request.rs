pub use crate::prelude::*;

/// Query parameters for listAssumableRoles
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct ListAssumableRolesQueryRequest {
    /// The account whose roles to list, prefixed `biz_`.
    #[serde(default)]
    pub account_id: String,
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
}

impl ListAssumableRolesQueryRequest {
    pub fn builder() -> ListAssumableRolesQueryRequestBuilder {
        <ListAssumableRolesQueryRequestBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct ListAssumableRolesQueryRequestBuilder {
    account_id: Option<String>,
    first: Option<i64>,
    after: Option<String>,
    last: Option<i64>,
    before: Option<String>,
}

impl ListAssumableRolesQueryRequestBuilder {
    pub fn account_id(mut self, value: impl Into<String>) -> Self {
        self.account_id = Some(value.into());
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

    pub fn last(mut self, value: i64) -> Self {
        self.last = Some(value);
        self
    }

    pub fn before(mut self, value: impl Into<String>) -> Self {
        self.before = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`ListAssumableRolesQueryRequest`].
    /// This method will fail if any of the following fields are not set:
    /// - [`account_id`](ListAssumableRolesQueryRequestBuilder::account_id)
    pub fn build(self) -> Result<ListAssumableRolesQueryRequest, BuildError> {
        Ok(ListAssumableRolesQueryRequest {
            account_id: self
                .account_id
                .ok_or_else(|| BuildError::missing_field("account_id"))?,
            first: self.first,
            after: self.after,
            last: self.last,
            before: self.before,
        })
    }
}
