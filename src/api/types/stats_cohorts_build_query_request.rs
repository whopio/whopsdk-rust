pub use crate::prelude::*;

/// Query parameters for build
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct StatsCohortsBuildQueryRequest {
    /// Comma-separated keys of 1 to 10 metrics. List the metrics with `GET /stats`.
    ///
    /// | Metric | Description |
    /// | --- | --- |
    /// | `ad_spend_usd` | Ad spend in US dollars, as each business is charged it. With mode=global, across Whop. |
    /// | `gmv_usd` | Gross merchandise value in US dollars, from the ledger. It counts payments into the balance of a business and passthrough GMV, less reversals. With mode=global or mode=public, across Whop. Without a mode, of the account named. |
    /// | `gross_profit_usd` | Whop's gross profit in US dollars, from the ledger. It is Whop's income less its costs, without FX gains and losses. A cost counts when its payment settles, so the last few days are too high until their costs count. With mode=global, across Whop. With mode=partners and account_id, of the businesses that the team of that partner organization referred. It counts each referred business from the UTC day the organization first referred it, also after the referral expires. |
    /// | `income_usd` | Whop's own income in US dollars, from the ledger. It is the signed sum of the ledger lines that Whop books as income. With mode=global, across Whop. With mode=partners and account_id, of the businesses that the team of that partner organization referred. It counts each referred business from the UTC day the organization first referred it, also after the referral expires. |
    /// | `member_count` | Number of members of the account, without drafted members. By `metadata_key`, the number of the account's newest 50,000 members that have each metadata key, for at most 500 keys. Filtered by `metadata_key`, the number of those newest members that have at least one of the keys. |
    /// | `network_volume_accounts` | Number of businesses with network volume. With mode=partners and account_id, it counts the businesses that the team of that partner organization referred. An interval counts the businesses with volume in that interval. Over a full period, it counts each business one time. |
    /// | `network_volume_members` | Number of team members with network volume. With mode=partners and account_id, it counts the members of that partner organization. A member counts when the businesses that the member referred had volume. An interval counts the members with volume in that interval. Over a full period, it counts each member one time. |
    /// | `network_volume_usd` | Network volume in US dollars. With mode=global, across Whop. With mode=platforms and account_id, of the connected accounts of that platform. With mode=partners and account_id, of the businesses that the team of that partner organization referred. It counts each referred business from the UTC day the organization first referred it, also after the referral expires. Without a mode, of the account named. |
    /// | `partner_average_first_volume_seconds` | Average time in seconds from the sign-up of a business with a partner organization to its first day of network volume for that organization. Read it with mode=partners and the account_id of the organization. A series puts each business in the interval of its first volume. An interval with no first volume has no value. |
    /// | `partner_signed_up_businesses` | Number of businesses that signed up with a partner organization. Read it with mode=partners and the account_id of the organization. A business signs up on the UTC day that its first referral with the organization starts. A referred subaccount is not counted. Its volume counts under its parent. |
    #[serde(default)]
    pub metrics: String,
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
    metrics: Option<String>,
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
    pub fn metrics(mut self, value: impl Into<String>) -> Self {
        self.metrics = Some(value.into());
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
    /// - [`metrics`](StatsCohortsBuildQueryRequestBuilder::metrics)
    /// - [`anchor`](StatsCohortsBuildQueryRequestBuilder::anchor)
    /// - [`interval`](StatsCohortsBuildQueryRequestBuilder::interval)
    pub fn build(self) -> Result<StatsCohortsBuildQueryRequest, BuildError> {
        Ok(StatsCohortsBuildQueryRequest {
            metrics: self
                .metrics
                .ok_or_else(|| BuildError::missing_field("metrics"))?,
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
