pub use crate::prelude::*;

/// Query parameters for list
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct LivestreamsListQueryRequest {
    /// Only livestreams in this livestreams experience, prefixed `exp_`. Without it, lists livestreams in every livestreams experience the caller can access.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub experience_id: Option<String>,
    /// When `true`, only pinned livestreams, newest `pinned_at` first. When `false`, only livestreams that are not pinned.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub pinned: Option<bool>,
    /// Only livestreams whose `recording_status` is one of these.
    #[serde(default)]
    pub recording_statuses: Vec<Option<ListLivestreamsRequestRecordingStatusesItem>>,
    /// Only livestreams with this `status`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub status: Option<ListLivestreamsRequestStatus>,
    /// The field to sort livestreams by. When `order` and `direction` are omitted, pinned livestreams keep their pinned order.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub order: Option<ListLivestreamsRequestOrder>,
    /// Sort direction.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub direction: Option<ListLivestreamsRequestDirection>,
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
    /// Set to `true` to return the number of matching results in `page_info.total_count`. Send `first=0` as well to return the count without any results.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub include_total_count: Option<bool>,
    /// Deprecated: send `status` set to `ended` with `recording_statuses` instead. When `true`, lists ended livestreams that were recorded, including recordings still processing.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub recorded: Option<bool>,
}

impl LivestreamsListQueryRequest {
    pub fn builder() -> LivestreamsListQueryRequestBuilder {
        <LivestreamsListQueryRequestBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct LivestreamsListQueryRequestBuilder {
    experience_id: Option<String>,
    pinned: Option<bool>,
    recording_statuses: Option<Vec<Option<ListLivestreamsRequestRecordingStatusesItem>>>,
    status: Option<ListLivestreamsRequestStatus>,
    order: Option<ListLivestreamsRequestOrder>,
    direction: Option<ListLivestreamsRequestDirection>,
    first: Option<i64>,
    after: Option<String>,
    last: Option<i64>,
    before: Option<String>,
    include_total_count: Option<bool>,
    recorded: Option<bool>,
}

impl LivestreamsListQueryRequestBuilder {
    pub fn experience_id(mut self, value: impl Into<String>) -> Self {
        self.experience_id = Some(value.into());
        self
    }

    pub fn pinned(mut self, value: bool) -> Self {
        self.pinned = Some(value);
        self
    }

    pub fn recording_statuses(
        mut self,
        value: Vec<Option<ListLivestreamsRequestRecordingStatusesItem>>,
    ) -> Self {
        self.recording_statuses = Some(value);
        self
    }

    pub fn status(mut self, value: ListLivestreamsRequestStatus) -> Self {
        self.status = Some(value);
        self
    }

    pub fn order(mut self, value: ListLivestreamsRequestOrder) -> Self {
        self.order = Some(value);
        self
    }

    pub fn direction(mut self, value: ListLivestreamsRequestDirection) -> Self {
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

    pub fn include_total_count(mut self, value: bool) -> Self {
        self.include_total_count = Some(value);
        self
    }

    pub fn recorded(mut self, value: bool) -> Self {
        self.recorded = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`LivestreamsListQueryRequest`].
    /// This method will fail if any of the following fields are not set:
    /// - [`recording_statuses`](LivestreamsListQueryRequestBuilder::recording_statuses)
    pub fn build(self) -> Result<LivestreamsListQueryRequest, BuildError> {
        Ok(LivestreamsListQueryRequest {
            experience_id: self.experience_id,
            pinned: self.pinned,
            recording_statuses: self
                .recording_statuses
                .ok_or_else(|| BuildError::missing_field("recording_statuses"))?,
            status: self.status,
            order: self.order,
            direction: self.direction,
            first: self.first,
            after: self.after,
            last: self.last,
            before: self.before,
            include_total_count: self.include_total_count,
            recorded: self.recorded,
        })
    }
}
