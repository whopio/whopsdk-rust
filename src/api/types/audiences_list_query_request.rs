pub use crate::prelude::*;

/// Query parameters for list
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct AudiencesListQueryRequest {
    /// Account ID, prefixed `biz_`. Required unless you pass `ad_campaign_ids`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub account_id: Option<String>,
    /// Audience ID, prefixed `adaud_`, used to filter the response to one audience.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub audience_id: Option<String>,
    /// Filter by custom or lookalike audiences.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub audience_type: Option<ListAudiencesRequestAudienceType>,
    /// Filter by uploaded customer lists, Whop People filters, or social engagement.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub source_type: Option<ListAudiencesRequestSourceType>,
    /// Campaign IDs, prefixed `adcamp_`, used in place of `account_id` through the open advertising supply protocol. Lists non-PII People filters on unclaimed campaigns and hashed customer lists on campaigns you currently hold.
    #[serde(default)]
    pub ad_campaign_ids: Vec<Option<String>>,
    /// Number of results to return from the start of the range.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub first: Option<i64>,
    /// Return results after this cursor. Use `page_info.end_cursor` from the previous response to fetch the next page.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub after: Option<String>,
}

impl AudiencesListQueryRequest {
    pub fn builder() -> AudiencesListQueryRequestBuilder {
        <AudiencesListQueryRequestBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct AudiencesListQueryRequestBuilder {
    account_id: Option<String>,
    audience_id: Option<String>,
    audience_type: Option<ListAudiencesRequestAudienceType>,
    source_type: Option<ListAudiencesRequestSourceType>,
    ad_campaign_ids: Option<Vec<Option<String>>>,
    first: Option<i64>,
    after: Option<String>,
}

impl AudiencesListQueryRequestBuilder {
    pub fn account_id(mut self, value: impl Into<String>) -> Self {
        self.account_id = Some(value.into());
        self
    }

    pub fn audience_id(mut self, value: impl Into<String>) -> Self {
        self.audience_id = Some(value.into());
        self
    }

    pub fn audience_type(mut self, value: ListAudiencesRequestAudienceType) -> Self {
        self.audience_type = Some(value);
        self
    }

    pub fn source_type(mut self, value: ListAudiencesRequestSourceType) -> Self {
        self.source_type = Some(value);
        self
    }

    pub fn ad_campaign_ids(mut self, value: Vec<Option<String>>) -> Self {
        self.ad_campaign_ids = Some(value);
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

    /// Consumes the builder and constructs a [`AudiencesListQueryRequest`].
    /// This method will fail if any of the following fields are not set:
    /// - [`ad_campaign_ids`](AudiencesListQueryRequestBuilder::ad_campaign_ids)
    pub fn build(self) -> Result<AudiencesListQueryRequest, BuildError> {
        Ok(AudiencesListQueryRequest {
            account_id: self.account_id,
            audience_id: self.audience_id,
            audience_type: self.audience_type,
            source_type: self.source_type,
            ad_campaign_ids: self
                .ad_campaign_ids
                .ok_or_else(|| BuildError::missing_field("ad_campaign_ids"))?,
            first: self.first,
            after: self.after,
        })
    }
}
