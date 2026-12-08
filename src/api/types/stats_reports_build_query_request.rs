pub use crate::prelude::*;

/// Query parameters for build
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct StatsReportsBuildQueryRequest {
    /// Comma-separated keys of 1 to 10 metrics. List the metrics with `GET /stats`.
    ///
    /// | Metric | Description |
    /// | --- | --- |
    /// | `ad_spend_usd` | Ad spend in US dollars, as each business is charged it. With mode=global, across Whop. |
    /// | `gmv_usd` | Gross merchandise value in US dollars, from the ledger. It counts payments into the balance of a business and passthrough GMV, less reversals. With mode=global or mode=public, across Whop. Without a mode, of the account named. |
    /// | `gross_profit_usd` | Whop's gross profit in US dollars, from the ledger. It is Whop's income less its costs, without FX gains and losses. A cost counts when its payment settles, so the last few days are too high until their costs count. With mode=global, across Whop. With mode=partners and account_id, of the businesses that the team of that partner organization referred. It counts each referred business from the UTC day the organization first referred it, also after the referral expires. |
    /// | `income_usd` | Whop's own income in US dollars, from the ledger. It is the signed sum of the ledger lines that Whop books as income. With mode=global, across Whop. With mode=partners and account_id, of the businesses that the team of that partner organization referred. It counts each referred business from the UTC day the organization first referred it, also after the referral expires. |
    /// | `member_count` | Number of members of the account, without drafted members. By `metadata_key`, the number of the account's newest 50,000 members that have each metadata key, for at most 500 keys. Filtered by `metadata_key`, the number of those newest members that have at least one of the keys. |
    /// | `network_volume_usd` | Network volume in US dollars. With mode=global, across Whop. With mode=platforms and account_id, of the connected accounts of that platform. With mode=partners and account_id, of the businesses that the team of that partner organization referred. It counts each referred business from the UTC day the organization first referred it, also after the referral expires. Without a mode, of the account named. |
    /// | `partners_payouts_usd` | What partners are paid on businesses' sales and other income, in US dollars, at the time each payout was created. A payout counts at its projected amount until it settles, then at the amount paid. It counts first tier, second tier, blueprint and deal participant payouts that are awaiting settlement, pending or completed, commission advances included. With mode=global, across Whop. With mode=partners and account_id, the payouts credited to that partner organization, each under the business it was earned on or that business's parent. |
    #[serde(default)]
    pub metrics: String,
    /// Whose figures to read. Each metric must have the mode. Defaults to `owner`, the account or user named.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub mode: Option<BuildReportsRequestMode>,
    /// Account to read, prefixed `biz_`. Defaults to the account of your credential.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub account_id: Option<String>,
    /// Comma-separated accounts to read together, 1 to 50, each prefixed `biz_`. Use it in place of `account_id`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub account_ids: Option<String>,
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
    /// Adds a second period. `previous_period` is the period of the same length before. `previous_year` is the same period one year before.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub compare_to: Option<BuildReportsRequestCompareTo>,
    /// Property that splits the answer into one row for each value, such as `source`. Each metric must have the property. A property also filters the answer: pass its key with a comma-separated list of values.
    ///
    /// | Property | Description |
    /// | --- | --- |
    /// | `account` | Business that the figures came from, prefixed `biz_`. Figures of users, and figures that came from no business, have no account. |
    /// | `account_country` | Country of the account. |
    /// | `business_type` | Business type of the account, such as `education`. |
    /// | `category` | Category of the ledger line, such as `application_fee`. |
    /// | `customer_country` | Country of the customer who paid. |
    /// | `daily_budget_band` | Band of the daily budget of the ad campaign that spent, in US dollars, such as `100_250` or `no_daily_budget`. |
    /// | `industry_type` | Industry type of the account. Each industry type is in one business type. |
    /// | `member` | Member of the team of a partner organization, prefixed `mber_`. |
    /// | `metadata_key` | Key in the metadata of the records that a metric counts, such as members. |
    /// | `product_category` | Category of the product that was sold. |
    /// | `source` | Kind of money movement, such as `payments`, `withdrawals` or `card_spend`. |
    /// | `status` | Status of the records a metric counts, such as `pending` or `completed`. |
    /// | `tier` | Partner tier of a payout: `first`, `second`, `blueprint` or `deal_participants`. |
    #[serde(skip_serializing_if = "Option::is_none")]
    pub breakdown_by: Option<String>,
    /// With `breakdown_by`, how many values keep a row of their own: the largest by the metric over the period, from 1 to 500. The rest are summed into one more row, whose property has a `null` `id`. Takes one metric and no `compare_to`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub breakdown_limit: Option<i64>,
    /// Trailing span that each value includes, such as `30d`. Each metric must have the window.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub window: Option<String>,
    /// How each metric becomes one value over the period. Defaults to the first aggregation of each metric.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub aggregation: Option<BuildReportsRequestAggregation>,
    /// Interval that `aggregation=average` divides by, such as `day`. Required with `average`. Not used with other aggregations.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub interval: Option<String>,
    /// Metric that ranks the rows, by its value in the first period. Defaults to the first metric.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub order: Option<String>,
    /// Direction of the ranking. Defaults to `desc`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub direction: Option<BuildReportsRequestDirection>,
    /// Number of results to return from the start of the range.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub first: Option<i64>,
    /// Return results after this cursor. Use `page_info.end_cursor` from the previous response to fetch the next page.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub after: Option<String>,
}

impl StatsReportsBuildQueryRequest {
    pub fn builder() -> StatsReportsBuildQueryRequestBuilder {
        <StatsReportsBuildQueryRequestBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct StatsReportsBuildQueryRequestBuilder {
    metrics: Option<String>,
    mode: Option<BuildReportsRequestMode>,
    account_id: Option<String>,
    account_ids: Option<String>,
    user_id: Option<String>,
    period: Option<String>,
    from: Option<String>,
    to: Option<String>,
    compare_to: Option<BuildReportsRequestCompareTo>,
    breakdown_by: Option<String>,
    breakdown_limit: Option<i64>,
    window: Option<String>,
    aggregation: Option<BuildReportsRequestAggregation>,
    interval: Option<String>,
    order: Option<String>,
    direction: Option<BuildReportsRequestDirection>,
    first: Option<i64>,
    after: Option<String>,
}

impl StatsReportsBuildQueryRequestBuilder {
    pub fn metrics(mut self, value: impl Into<String>) -> Self {
        self.metrics = Some(value.into());
        self
    }

    pub fn mode(mut self, value: BuildReportsRequestMode) -> Self {
        self.mode = Some(value);
        self
    }

    pub fn account_id(mut self, value: impl Into<String>) -> Self {
        self.account_id = Some(value.into());
        self
    }

    pub fn account_ids(mut self, value: impl Into<String>) -> Self {
        self.account_ids = Some(value.into());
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

    pub fn compare_to(mut self, value: BuildReportsRequestCompareTo) -> Self {
        self.compare_to = Some(value);
        self
    }

    pub fn breakdown_by(mut self, value: impl Into<String>) -> Self {
        self.breakdown_by = Some(value.into());
        self
    }

    pub fn breakdown_limit(mut self, value: i64) -> Self {
        self.breakdown_limit = Some(value);
        self
    }

    pub fn window(mut self, value: impl Into<String>) -> Self {
        self.window = Some(value.into());
        self
    }

    pub fn aggregation(mut self, value: BuildReportsRequestAggregation) -> Self {
        self.aggregation = Some(value);
        self
    }

    pub fn interval(mut self, value: impl Into<String>) -> Self {
        self.interval = Some(value.into());
        self
    }

    pub fn order(mut self, value: impl Into<String>) -> Self {
        self.order = Some(value.into());
        self
    }

    pub fn direction(mut self, value: BuildReportsRequestDirection) -> Self {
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

    /// Consumes the builder and constructs a [`StatsReportsBuildQueryRequest`].
    /// This method will fail if any of the following fields are not set:
    /// - [`metrics`](StatsReportsBuildQueryRequestBuilder::metrics)
    pub fn build(self) -> Result<StatsReportsBuildQueryRequest, BuildError> {
        Ok(StatsReportsBuildQueryRequest {
            metrics: self
                .metrics
                .ok_or_else(|| BuildError::missing_field("metrics"))?,
            mode: self.mode,
            account_id: self.account_id,
            account_ids: self.account_ids,
            user_id: self.user_id,
            period: self.period,
            from: self.from,
            to: self.to,
            compare_to: self.compare_to,
            breakdown_by: self.breakdown_by,
            breakdown_limit: self.breakdown_limit,
            window: self.window,
            aggregation: self.aggregation,
            interval: self.interval,
            order: self.order,
            direction: self.direction,
            first: self.first,
            after: self.after,
        })
    }
}
