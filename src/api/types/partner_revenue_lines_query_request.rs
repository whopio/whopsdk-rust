pub use crate::prelude::*;

/// Query parameters for partnerRevenueLines
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct PartnerRevenueLinesQueryRequest {
    /// Partner business to report on, prefixed `biz_`.
    #[serde(default)]
    pub referring_account_id: String,
    /// `revenue_line` for one row per revenue line. Omit it for one row per window with the total commission.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub breakdown_by: Option<PartnerRevenueLinesReportsRequestBreakdownBy>,
    /// Comma-separated columns to return on each row. Defaults to `commission,paid`. `income_source` is available on `revenue_line` rows.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub columns: Option<String>,
    /// Comma-separated windows of at most 366 days, at most four, in the syntax every report accepts. Each window covers whole days, through the end of its last day. A `prev:` window covers as many days and ends where the window it precedes starts. Defaults to `30d`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub windows: Option<String>,
    /// IANA zone that the days of each window fall in. Defaults to `Etc/UTC`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub time_zone: Option<String>,
    /// Comma-separated revenue lines to keep.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub revenue_line: Option<String>,
    /// Comma-separated income sources to keep.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub income_source: Option<String>,
    /// The requested metric that ranks rows, by its value in the first window. Defaults to the first requested metric.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub order: Option<PartnerRevenueLinesReportsRequestOrder>,
    /// Ranking direction. Defaults to `desc`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub direction: Option<PartnerRevenueLinesReportsRequestDirection>,
    /// Currency code to return money in. Defaults to `usd`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub convert_to: Option<String>,
    /// Number of results to return from the start of the range.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub first: Option<i64>,
    /// Return results after this cursor. Use `page_info.end_cursor` from the previous response to fetch the next page.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub after: Option<String>,
    /// Whose figures the report reads, one of the modes the report has. `global` reads all of Whop with nothing left out.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub mode: Option<PartnerRevenueLinesReportsRequestMode>,
}

impl PartnerRevenueLinesQueryRequest {
    pub fn builder() -> PartnerRevenueLinesQueryRequestBuilder {
        <PartnerRevenueLinesQueryRequestBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct PartnerRevenueLinesQueryRequestBuilder {
    referring_account_id: Option<String>,
    breakdown_by: Option<PartnerRevenueLinesReportsRequestBreakdownBy>,
    columns: Option<String>,
    windows: Option<String>,
    time_zone: Option<String>,
    revenue_line: Option<String>,
    income_source: Option<String>,
    order: Option<PartnerRevenueLinesReportsRequestOrder>,
    direction: Option<PartnerRevenueLinesReportsRequestDirection>,
    convert_to: Option<String>,
    first: Option<i64>,
    after: Option<String>,
    mode: Option<PartnerRevenueLinesReportsRequestMode>,
}

impl PartnerRevenueLinesQueryRequestBuilder {
    pub fn referring_account_id(mut self, value: impl Into<String>) -> Self {
        self.referring_account_id = Some(value.into());
        self
    }

    pub fn breakdown_by(mut self, value: PartnerRevenueLinesReportsRequestBreakdownBy) -> Self {
        self.breakdown_by = Some(value);
        self
    }

    pub fn columns(mut self, value: impl Into<String>) -> Self {
        self.columns = Some(value.into());
        self
    }

    pub fn windows(mut self, value: impl Into<String>) -> Self {
        self.windows = Some(value.into());
        self
    }

    pub fn time_zone(mut self, value: impl Into<String>) -> Self {
        self.time_zone = Some(value.into());
        self
    }

    pub fn revenue_line(mut self, value: impl Into<String>) -> Self {
        self.revenue_line = Some(value.into());
        self
    }

    pub fn income_source(mut self, value: impl Into<String>) -> Self {
        self.income_source = Some(value.into());
        self
    }

    pub fn order(mut self, value: PartnerRevenueLinesReportsRequestOrder) -> Self {
        self.order = Some(value);
        self
    }

    pub fn direction(mut self, value: PartnerRevenueLinesReportsRequestDirection) -> Self {
        self.direction = Some(value);
        self
    }

    pub fn convert_to(mut self, value: impl Into<String>) -> Self {
        self.convert_to = Some(value.into());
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

    pub fn mode(mut self, value: PartnerRevenueLinesReportsRequestMode) -> Self {
        self.mode = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`PartnerRevenueLinesQueryRequest`].
    /// This method will fail if any of the following fields are not set:
    /// - [`referring_account_id`](PartnerRevenueLinesQueryRequestBuilder::referring_account_id)
    pub fn build(self) -> Result<PartnerRevenueLinesQueryRequest, BuildError> {
        Ok(PartnerRevenueLinesQueryRequest {
            referring_account_id: self
                .referring_account_id
                .ok_or_else(|| BuildError::missing_field("referring_account_id"))?,
            breakdown_by: self.breakdown_by,
            columns: self.columns,
            windows: self.windows,
            time_zone: self.time_zone,
            revenue_line: self.revenue_line,
            income_source: self.income_source,
            order: self.order,
            direction: self.direction,
            convert_to: self.convert_to,
            first: self.first,
            after: self.after,
            mode: self.mode,
        })
    }
}
