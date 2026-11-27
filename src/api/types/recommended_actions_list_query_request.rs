pub use crate::prelude::*;

/// Query parameters for list
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct RecommendedActionsListQueryRequest {
    /// Only this account's actions, prefixed `biz_`. Without it, a user gets the actions of every account they can read that has Economic Intelligence. An account credential gets its own account.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub account_id: Option<String>,
    /// Only actions in any of these statuses. Repeat the parameter to pass several.
    #[serde(default)]
    pub statuses: Vec<Option<ListRecommendedActionsRequestStatusesItem>>,
    /// Field to sort by. With `lift`, the list holds only the actions whose experiment has a result.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub order: Option<ListRecommendedActionsRequestOrder>,
    /// Sort direction.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub direction: Option<ListRecommendedActionsRequestDirection>,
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

impl RecommendedActionsListQueryRequest {
    pub fn builder() -> RecommendedActionsListQueryRequestBuilder {
        <RecommendedActionsListQueryRequestBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct RecommendedActionsListQueryRequestBuilder {
    account_id: Option<String>,
    statuses: Option<Vec<Option<ListRecommendedActionsRequestStatusesItem>>>,
    order: Option<ListRecommendedActionsRequestOrder>,
    direction: Option<ListRecommendedActionsRequestDirection>,
    first: Option<i64>,
    after: Option<String>,
    last: Option<i64>,
    before: Option<String>,
}

impl RecommendedActionsListQueryRequestBuilder {
    pub fn account_id(mut self, value: impl Into<String>) -> Self {
        self.account_id = Some(value.into());
        self
    }

    pub fn statuses(
        mut self,
        value: Vec<Option<ListRecommendedActionsRequestStatusesItem>>,
    ) -> Self {
        self.statuses = Some(value);
        self
    }

    pub fn order(mut self, value: ListRecommendedActionsRequestOrder) -> Self {
        self.order = Some(value);
        self
    }

    pub fn direction(mut self, value: ListRecommendedActionsRequestDirection) -> Self {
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

    pub fn last(mut self, value: i64) -> Self {
        self.last = Some(value);
        self
    }

    pub fn before(mut self, value: impl Into<String>) -> Self {
        self.before = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`RecommendedActionsListQueryRequest`].
    /// This method will fail if any of the following fields are not set:
    /// - [`statuses`](RecommendedActionsListQueryRequestBuilder::statuses)
    pub fn build(self) -> Result<RecommendedActionsListQueryRequest, BuildError> {
        Ok(RecommendedActionsListQueryRequest {
            account_id: self.account_id,
            statuses: self
                .statuses
                .ok_or_else(|| BuildError::missing_field("statuses"))?,
            order: self.order,
            direction: self.direction,
            first: self.first,
            after: self.after,
            last: self.last,
            before: self.before,
        })
    }
}
