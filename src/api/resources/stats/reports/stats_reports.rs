use crate::api::*;
use crate::{ApiError, ClientConfig, HttpClient, QueryBuilder, RequestOptions};
use reqwest::Method;

pub struct ReportsClient {
    pub http_client: HttpClient,
}

impl ReportsClient {
    pub fn new(config: ClientConfig) -> Result<Self, ApiError> {
        Ok(Self {
            http_client: HttpClient::new(config.clone())?,
        })
    }

    /// Lists every report: the aggregates that are not bucketed over time, with the breakdowns and columns each one accepts. Use it to discover what a report can return before you retrieve it. For a bucketed series, use `GET /stats/time_series`.
    ///
    /// # Arguments
    ///
    /// * `options` - Additional request options such as headers, timeout, etc.
    ///
    /// # Returns
    ///
    /// JSON response from the API
    ///
    /// # Examples
    ///
    /// ```no_run
    /// use whop_sdk::prelude::*;
    ///
    /// #[tokio::main]
    /// async fn main() {
    ///     let config = ClientConfig {
    ///         token: Some("<token>".to_string()),
    ///         ..Default::default()
    ///     };
    ///     let client = Whop::new(config).expect("Failed to build client");
    ///     client.stats.reports.list(None).await;
    /// }
    /// ```
    pub async fn list(
        &self,
        options: Option<RequestOptions>,
    ) -> Result<ListReportsResponse, ApiError> {
        let options = {
            let mut o = options.unwrap_or_default();
            o.additional_headers
                .entry("Api-Version-Date".to_string())
                .or_insert_with(|| "2026-11-25".to_string());
            Some(o)
        };
        let base_url = self
            .http_client
            .config()
            .service_url(|environment| environment.api_url());
        self.http_client
            .execute_request_with_base_url(
                base_url,
                Method::GET,
                "stats/reports",
                None,
                None,
                options,
            )
            .await
    }

    /// The revenue lines charged to the businesses that the team of a partner business referred. Each row shows the commission paid to the partner business on that line. Lines that share an income source show the whole commission of that source. A team member who is not an owner sees only the referrals of their own team. While a day of the window is still being read, `commission` and `paid` are `null` on every row. A line may be missing. The days fill within minutes, so read the report again.
    ///
    /// # Arguments
    ///
    /// * `referring_account_id` - Partner business to report on, prefixed `biz_`.
    /// * `breakdown_by` - `revenue_line` for one row per revenue line. Omit it for one row per window with the total commission.
    /// * `columns` - Comma-separated columns to return on each row. Defaults to `commission,paid`. `income_source` is available on `revenue_line` rows.
    /// * `windows` - Comma-separated windows of at most 366 days, at most four, in the syntax every report accepts. Each window covers whole days, through the end of its last day. A `prev:` window covers as many days and ends where the window it precedes starts. Defaults to `30d`.
    /// * `time_zone` - IANA zone that the days of each window fall in. Defaults to `Etc/UTC`.
    /// * `revenue_line` - Comma-separated revenue lines to keep.
    /// * `income_source` - Comma-separated income sources to keep.
    /// * `order` - The requested metric that ranks rows, by its value in the first window. Defaults to the first requested metric.
    /// * `direction` - Ranking direction. Defaults to `desc`.
    /// * `convert_to` - Currency code to return money in. Defaults to `usd`.
    /// * `first` - Number of results to return from the start of the range.
    /// * `after` - Return results after this cursor. Use `page_info.end_cursor` from the previous response to fetch the next page.
    /// * `mode` - Whose figures the report reads, one of the modes the report has. `global` reads all of Whop with nothing left out.
    /// * `options` - Additional request options such as headers, timeout, etc.
    ///
    /// # Returns
    ///
    /// JSON response from the API
    ///
    /// # Examples
    ///
    /// ```no_run
    /// use whop_sdk::prelude::*;
    ///
    /// #[tokio::main]
    /// async fn main() {
    ///     let config = ClientConfig {
    ///         token: Some("<token>".to_string()),
    ///         ..Default::default()
    ///     };
    ///     let client = Whop::new(config).expect("Failed to build client");
    ///     client
    ///         .stats
    ///         .reports
    ///         .partner_revenue_lines(
    ///             &PartnerRevenueLinesQueryRequest {
    ///                 referring_account_id: "referring_account_id".to_string(),
    ///                 breakdown_by: None,
    ///                 columns: None,
    ///                 windows: None,
    ///                 time_zone: None,
    ///                 revenue_line: None,
    ///                 income_source: None,
    ///                 order: None,
    ///                 direction: None,
    ///                 convert_to: None,
    ///                 first: None,
    ///                 after: None,
    ///                 mode: None,
    ///             },
    ///             None,
    ///         )
    ///         .await;
    /// }
    /// ```
    pub async fn partner_revenue_lines(
        &self,
        request: &PartnerRevenueLinesQueryRequest,
        options: Option<RequestOptions>,
    ) -> Result<PartnerRevenueLinesReportsResponse, ApiError> {
        let options = {
            let mut o = options.unwrap_or_default();
            o.additional_headers
                .entry("Api-Version-Date".to_string())
                .or_insert_with(|| "2026-11-25".to_string());
            Some(o)
        };
        let base_url = self
            .http_client
            .config()
            .service_url(|environment| environment.api_url());
        self.http_client
            .execute_request_with_base_url(
                base_url,
                Method::GET,
                "stats/reports/partner_revenue_lines",
                None,
                QueryBuilder::new()
                    .string("referring_account_id", request.referring_account_id.clone())
                    .serialize("breakdown_by", request.breakdown_by.clone())
                    .string("columns", request.columns.clone())
                    .string("windows", request.windows.clone())
                    .string("time_zone", request.time_zone.clone())
                    .string("revenue_line", request.revenue_line.clone())
                    .string("income_source", request.income_source.clone())
                    .serialize("order", request.order.clone())
                    .serialize("direction", request.direction.clone())
                    .string("convert_to", request.convert_to.clone())
                    .int("first", request.first.clone())
                    .string("after", request.after.clone())
                    .serialize("mode", request.mode.clone())
                    .build(),
                options,
            )
            .await
    }

    /// Retrieves payments across all of Whop for up to four windows at once. Pass `breakdown_by` to split them by business type, industry type, product category, account country or customer country. The report covers the whole platform, so it takes no `account_id`. Only users with Trends access can read it, from whop.com, the Whop apps, the Whop CLI or the Whop MCP.
    ///
    /// # Arguments
    ///
    /// * `breakdown_by` - What each row is. Omit it for one row per window, holding the window's total.
    /// * `columns` - Comma-separated properties and metrics to return on each row. `business_type` can ride along on `industry_type` rows. Defaults to `gross_revenue,businesses`.
    /// * `windows` - Comma-separated windows, at most four: `1d`, `7d`, `30d`, `90d`, `365d`, `mtd`, `qtd`, `ytd`, `all_time`, an explicit `2026-09-01..2026-10-01`, any of these prefixed `prev:` for the equal-length period before, or suffixed `@2026-09-01` to end earlier. Defaults to `30d`.
    /// * `time_zone` - IANA zone that day, month, quarter and year boundaries fall in. Defaults to `Etc/UTC`.
    /// * `order` - The requested metric that ranks rows, by its value in the first window. Defaults to the first requested metric.
    /// * `direction` - Ranking direction. Defaults to `desc`.
    /// * `convert_to` - Currency every money metric is converted into. Defaults to `usd`.
    /// * `business_type` - Only counts payments to businesses of these comma-separated business types, such as `education`.
    /// * `industry_type` - Only counts payments to businesses in these comma-separated industry types, such as `options_trading`.
    /// * `product_category` - Only counts payments for products in these comma-separated product categories, such as `algo_trading_program`.
    /// * `account_country` - Only counts payments to accounts located in these comma-separated countries, as ISO 3166-1 alpha-2 codes such as `US`.
    /// * `customer_country` - Only counts payments from customers in these comma-separated countries, as ISO 3166-1 alpha-2 codes such as `US`.
    /// * `blueprint` - Only counts payments to businesses with an app created from one of these comma-separated blueprint app IDs, such as `app_xxxxxxxxxxxxxx`.
    /// * `first` - Number of results to return from the start of the range.
    /// * `after` - Return results after this cursor. Use `page_info.end_cursor` from the previous response to fetch the next page.
    /// * `mode` - Whose figures the report reads, one of the modes the report has. `global` reads all of Whop with nothing left out.
    /// * `options` - Additional request options such as headers, timeout, etc.
    ///
    /// # Returns
    ///
    /// JSON response from the API
    ///
    /// # Examples
    ///
    /// ```no_run
    /// use whop_sdk::prelude::*;
    ///
    /// #[tokio::main]
    /// async fn main() {
    ///     let config = ClientConfig {
    ///         token: Some("<token>".to_string()),
    ///         ..Default::default()
    ///     };
    ///     let client = Whop::new(config).expect("Failed to build client");
    ///     client
    ///         .stats
    ///         .reports
    ///         .platform_trends(
    ///             &PlatformTrendsQueryRequest {
    ///                 ..Default::default()
    ///             },
    ///             None,
    ///         )
    ///         .await;
    /// }
    /// ```
    pub async fn platform_trends(
        &self,
        request: &PlatformTrendsQueryRequest,
        options: Option<RequestOptions>,
    ) -> Result<PlatformTrendsReportsResponse, ApiError> {
        let options = {
            let mut o = options.unwrap_or_default();
            o.additional_headers
                .entry("Api-Version-Date".to_string())
                .or_insert_with(|| "2026-11-25".to_string());
            Some(o)
        };
        let base_url = self
            .http_client
            .config()
            .service_url(|environment| environment.api_url());
        self.http_client
            .execute_request_with_base_url(
                base_url,
                Method::GET,
                "stats/reports/platform_trends",
                None,
                QueryBuilder::new()
                    .serialize("breakdown_by", request.breakdown_by.clone())
                    .string("columns", request.columns.clone())
                    .string("windows", request.windows.clone())
                    .string("time_zone", request.time_zone.clone())
                    .serialize("order", request.order.clone())
                    .serialize("direction", request.direction.clone())
                    .string("convert_to", request.convert_to.clone())
                    .string("business_type", request.business_type.clone())
                    .string("industry_type", request.industry_type.clone())
                    .string("product_category", request.product_category.clone())
                    .string("account_country", request.account_country.clone())
                    .string("customer_country", request.customer_country.clone())
                    .string("blueprint", request.blueprint.clone())
                    .int("first", request.first.clone())
                    .string("after", request.after.clone())
                    .serialize("mode", request.mode.clone())
                    .build(),
                options,
            )
            .await
    }
}
