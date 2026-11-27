pub use crate::prelude::*;

/// Query parameters for platformTrends
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct PlatformTrendsQueryRequest {
    /// What each row is. Omit it for one row per window, holding the window's total.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub breakdown_by: Option<PlatformTrendsReportsRequestBreakdownBy>,
    /// Comma-separated properties and metrics to return on each row. `business_type` can ride along on `industry_type` rows. Defaults to `gross_revenue,businesses`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub columns: Option<String>,
    /// Comma-separated windows, at most four: `1d`, `7d`, `30d`, `90d`, `365d`, `mtd`, `qtd`, `ytd`, `all_time`, an explicit `2026-09-01..2026-10-01`, any of these prefixed `prev:` for the equal-length period before, or suffixed `@2026-09-01` to end earlier. Defaults to `30d`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub windows: Option<String>,
    /// IANA zone that day, month, quarter and year boundaries fall in. Defaults to `Etc/UTC`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub time_zone: Option<String>,
    /// The requested metric that ranks rows, by its value in the first window. Defaults to the first requested metric.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub order: Option<PlatformTrendsReportsRequestOrder>,
    /// Ranking direction. Defaults to `desc`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub direction: Option<PlatformTrendsReportsRequestDirection>,
    /// Currency every money metric is converted into. Defaults to `usd`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub convert_to: Option<String>,
    /// Only counts payments to businesses of these comma-separated business types, such as `education`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub business_type: Option<String>,
    /// Only counts payments to businesses in these comma-separated industry types, such as `options_trading`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub industry_type: Option<String>,
    /// Only counts payments for products in these comma-separated product categories, such as `algo_trading_program`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub product_category: Option<String>,
    /// Only counts payments to accounts located in these comma-separated countries, as ISO 3166-1 alpha-2 codes such as `US`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub account_country: Option<String>,
    /// Only counts payments from customers in these comma-separated countries, as ISO 3166-1 alpha-2 codes such as `US`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub customer_country: Option<String>,
    /// Only counts payments to businesses with an app created from one of these comma-separated blueprint app IDs, such as `app_xxxxxxxxxxxxxx`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub blueprint: Option<String>,
    /// Number of results to return from the start of the range.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub first: Option<i64>,
    /// Return results after this cursor. Use `page_info.end_cursor` from the previous response to fetch the next page.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub after: Option<String>,
    /// Whose figures the report reads, one of the modes the report has. `global` reads all of Whop with nothing left out.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub mode: Option<PlatformTrendsReportsRequestMode>,
}

impl PlatformTrendsQueryRequest {
    pub fn builder() -> PlatformTrendsQueryRequestBuilder {
        <PlatformTrendsQueryRequestBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct PlatformTrendsQueryRequestBuilder {
    breakdown_by: Option<PlatformTrendsReportsRequestBreakdownBy>,
    columns: Option<String>,
    windows: Option<String>,
    time_zone: Option<String>,
    order: Option<PlatformTrendsReportsRequestOrder>,
    direction: Option<PlatformTrendsReportsRequestDirection>,
    convert_to: Option<String>,
    business_type: Option<String>,
    industry_type: Option<String>,
    product_category: Option<String>,
    account_country: Option<String>,
    customer_country: Option<String>,
    blueprint: Option<String>,
    first: Option<i64>,
    after: Option<String>,
    mode: Option<PlatformTrendsReportsRequestMode>,
}

impl PlatformTrendsQueryRequestBuilder {
    pub fn breakdown_by(mut self, value: PlatformTrendsReportsRequestBreakdownBy) -> Self {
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

    pub fn order(mut self, value: PlatformTrendsReportsRequestOrder) -> Self {
        self.order = Some(value);
        self
    }

    pub fn direction(mut self, value: PlatformTrendsReportsRequestDirection) -> Self {
        self.direction = Some(value);
        self
    }

    pub fn convert_to(mut self, value: impl Into<String>) -> Self {
        self.convert_to = Some(value.into());
        self
    }

    pub fn business_type(mut self, value: impl Into<String>) -> Self {
        self.business_type = Some(value.into());
        self
    }

    pub fn industry_type(mut self, value: impl Into<String>) -> Self {
        self.industry_type = Some(value.into());
        self
    }

    pub fn product_category(mut self, value: impl Into<String>) -> Self {
        self.product_category = Some(value.into());
        self
    }

    pub fn account_country(mut self, value: impl Into<String>) -> Self {
        self.account_country = Some(value.into());
        self
    }

    pub fn customer_country(mut self, value: impl Into<String>) -> Self {
        self.customer_country = Some(value.into());
        self
    }

    pub fn blueprint(mut self, value: impl Into<String>) -> Self {
        self.blueprint = Some(value.into());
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

    pub fn mode(mut self, value: PlatformTrendsReportsRequestMode) -> Self {
        self.mode = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`PlatformTrendsQueryRequest`].
    pub fn build(self) -> Result<PlatformTrendsQueryRequest, BuildError> {
        Ok(PlatformTrendsQueryRequest {
            breakdown_by: self.breakdown_by,
            columns: self.columns,
            windows: self.windows,
            time_zone: self.time_zone,
            order: self.order,
            direction: self.direction,
            convert_to: self.convert_to,
            business_type: self.business_type,
            industry_type: self.industry_type,
            product_category: self.product_category,
            account_country: self.account_country,
            customer_country: self.customer_country,
            blueprint: self.blueprint,
            first: self.first,
            after: self.after,
            mode: self.mode,
        })
    }
}
