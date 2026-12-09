pub use crate::prelude::*;

/// Query parameters for build
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct StatsCohortsBuildQueryRequest {
    /// Comma-separated keys of additional metrics to read alongside `metric`. A request can read at most 10 metrics in total, including `metric`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub additional_metrics: Option<String>,
    /// Whose figures to read. Each metric must have the mode. Defaults to `owner`, the account or user named.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub mode: Option<BuildCohortsRequestMode>,
    /// Account to read, prefixed `biz_`. Defaults to the account of your credential.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub account_id: Option<String>,
    /// User to read, prefixed `user_`, for a metric that measures a user. Use it in place of `account_id`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub user_id: Option<String>,
    /// Period to read, up to now. Use a number of days such as `30d`, or `mtd`, `qtd` or `ytd`. Defaults to `30d`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub period: Option<String>,
    /// Start of the period, as an ISO 8601 date or timestamp. Use it with `to` in place of `period`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub from: Option<String>,
    /// End of the period, as an ISO 8601 date or timestamp. The period stops before this time.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub to: Option<String>,
    /// Event that puts an owner in a cohort, such as `first_network_volume_usd`. Each metric must have the anchor in `cohort_anchors`.
    #[serde(default)]
    pub anchor: String,
    /// Length of each cohort and of each age. Each metric must have the interval for the anchor.
    pub interval: BuildCohortsRequestInterval,
    /// Comma-separated ages to return, 1 to 120 whole numbers that increase, such as `0,1,2,3,6`. Defaults to every age the cohorts have reached.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ages: Option<String>,
}

impl StatsCohortsBuildQueryRequest {
    pub fn builder() -> StatsCohortsBuildQueryRequestBuilder {
        <StatsCohortsBuildQueryRequestBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct StatsCohortsBuildQueryRequestBuilder {
    additional_metrics: Option<String>,
    mode: Option<BuildCohortsRequestMode>,
    account_id: Option<String>,
    user_id: Option<String>,
    period: Option<String>,
    from: Option<String>,
    to: Option<String>,
    anchor: Option<String>,
    interval: Option<BuildCohortsRequestInterval>,
    ages: Option<String>,
}

impl StatsCohortsBuildQueryRequestBuilder {
    pub fn additional_metrics(mut self, value: impl Into<String>) -> Self {
        self.additional_metrics = Some(value.into());
        self
    }

    pub fn mode(mut self, value: BuildCohortsRequestMode) -> Self {
        self.mode = Some(value);
        self
    }

    pub fn account_id(mut self, value: impl Into<String>) -> Self {
        self.account_id = Some(value.into());
        self
    }

    pub fn user_id(mut self, value: impl Into<String>) -> Self {
        self.user_id = Some(value.into());
        self
    }

    pub fn period(mut self, value: impl Into<String>) -> Self {
        self.period = Some(value.into());
        self
    }

    pub fn from(mut self, value: impl Into<String>) -> Self {
        self.from = Some(value.into());
        self
    }

    pub fn to(mut self, value: impl Into<String>) -> Self {
        self.to = Some(value.into());
        self
    }

    pub fn anchor(mut self, value: impl Into<String>) -> Self {
        self.anchor = Some(value.into());
        self
    }

    pub fn interval(mut self, value: BuildCohortsRequestInterval) -> Self {
        self.interval = Some(value);
        self
    }

    pub fn ages(mut self, value: impl Into<String>) -> Self {
        self.ages = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`StatsCohortsBuildQueryRequest`].
    /// This method will fail if any of the following fields are not set:
    /// - [`anchor`](StatsCohortsBuildQueryRequestBuilder::anchor)
    /// - [`interval`](StatsCohortsBuildQueryRequestBuilder::interval)
    pub fn build(self) -> Result<StatsCohortsBuildQueryRequest, BuildError> {
        Ok(StatsCohortsBuildQueryRequest {
            additional_metrics: self.additional_metrics,
            mode: self.mode,
            account_id: self.account_id,
            user_id: self.user_id,
            period: self.period,
            from: self.from,
            to: self.to,
            anchor: self
                .anchor
                .ok_or_else(|| BuildError::missing_field("anchor"))?,
            interval: self
                .interval
                .ok_or_else(|| BuildError::missing_field("interval"))?,
            ages: self.ages,
        })
    }
}
