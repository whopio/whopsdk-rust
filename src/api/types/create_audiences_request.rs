pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct CreateAudiencesRequest {
    /// Account ID, prefixed `biz_`.
    #[serde(default)]
    pub account_id: String,
    /// Audience type. Defaults to `custom`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub audience_type: Option<CreateAudiencesRequestAudienceType>,
    /// People audiences only. When `true`, the default, Whop rebuilds membership twice a day. When `false`, the audience keeps the people it matched at creation. You cannot change it later.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub auto_refresh: Option<bool>,
    /// CSV audiences only. The CSV header for each identity field. Map `email`, `phone`, or both.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub column_mapping: Option<CreateAudiencesRequestColumnMapping>,
    /// Lookalikes only. Number of lookalike audiences to create, from 1 to 6.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub count: Option<i64>,
    /// CSV audiences only. File ID of the CSV, prefixed `file_`, from `POST /files`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub file_id: Option<String>,
    /// People audiences only. The filters that define membership, with the same keys as `GET /people`. `event_from` and `event_to` stay fixed when the audience rebuilds. For a rolling window, use `event_within_days`, `first_seen_within_days`, or `last_seen_within_days`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub filters: Option<HashMap<String, serde_json::Value>>,
    /// Audience display name. Required for custom audiences. Lookalikes take their name from the source audience.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    /// Lookalikes only. Total reach as a whole percent, from 1 to 20. It must divide evenly by `count`. For example, 3 audiences at 6% make the 0 to 2%, 2 to 4%, and 4 to 6% bands.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub percentage: Option<i64>,
    /// Lookalikes only. The ready custom audience to build from, prefixed `adaud_`. It must have at least 100 people.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub source_audience_id: Option<String>,
    /// Custom audience source. Defaults to `people_filter` when `filters` is set, otherwise `csv_upload`. Send only that source's fields.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub source_type: Option<CreateAudiencesRequestSourceType>,
}

impl CreateAudiencesRequest {
    pub fn builder() -> CreateAudiencesRequestBuilder {
        <CreateAudiencesRequestBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct CreateAudiencesRequestBuilder {
    account_id: Option<String>,
    audience_type: Option<CreateAudiencesRequestAudienceType>,
    auto_refresh: Option<bool>,
    column_mapping: Option<CreateAudiencesRequestColumnMapping>,
    count: Option<i64>,
    file_id: Option<String>,
    filters: Option<HashMap<String, serde_json::Value>>,
    name: Option<String>,
    percentage: Option<i64>,
    source_audience_id: Option<String>,
    source_type: Option<CreateAudiencesRequestSourceType>,
}

impl CreateAudiencesRequestBuilder {
    pub fn account_id(mut self, value: impl Into<String>) -> Self {
        self.account_id = Some(value.into());
        self
    }

    pub fn audience_type(mut self, value: CreateAudiencesRequestAudienceType) -> Self {
        self.audience_type = Some(value);
        self
    }

    pub fn auto_refresh(mut self, value: bool) -> Self {
        self.auto_refresh = Some(value);
        self
    }

    pub fn column_mapping(mut self, value: CreateAudiencesRequestColumnMapping) -> Self {
        self.column_mapping = Some(value);
        self
    }

    pub fn count(mut self, value: i64) -> Self {
        self.count = Some(value);
        self
    }

    pub fn file_id(mut self, value: impl Into<String>) -> Self {
        self.file_id = Some(value.into());
        self
    }

    pub fn filters(mut self, value: HashMap<String, serde_json::Value>) -> Self {
        self.filters = Some(value);
        self
    }

    pub fn name(mut self, value: impl Into<String>) -> Self {
        self.name = Some(value.into());
        self
    }

    pub fn percentage(mut self, value: i64) -> Self {
        self.percentage = Some(value);
        self
    }

    pub fn source_audience_id(mut self, value: impl Into<String>) -> Self {
        self.source_audience_id = Some(value.into());
        self
    }

    pub fn source_type(mut self, value: CreateAudiencesRequestSourceType) -> Self {
        self.source_type = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`CreateAudiencesRequest`].
    /// This method will fail if any of the following fields are not set:
    /// - [`account_id`](CreateAudiencesRequestBuilder::account_id)
    pub fn build(self) -> Result<CreateAudiencesRequest, BuildError> {
        Ok(CreateAudiencesRequest {
            account_id: self
                .account_id
                .ok_or_else(|| BuildError::missing_field("account_id"))?,
            audience_type: self.audience_type,
            auto_refresh: self.auto_refresh,
            column_mapping: self.column_mapping,
            count: self.count,
            file_id: self.file_id,
            filters: self.filters,
            name: self.name,
            percentage: self.percentage,
            source_audience_id: self.source_audience_id,
            source_type: self.source_type,
        })
    }
}
