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

    /// Builds a report of the metrics you name, with one value for each metric over the period. With `breakdown_by`, each period has one row for each value of the property, ranked by `order`. To get a value for each interval, use `GET /stats/time_series`.
    ///
    /// # Arguments
    ///
    /// * `metrics` - Comma-separated keys of 1 to 10 metrics. List the metrics with `GET /stats`.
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
    /// * `mode` - Whose figures to read. Each metric must have the mode. Defaults to `owner`, the account or user named.
    /// * `account_id` - Account to read, prefixed `biz_`. Defaults to the account of your credential.
    /// * `account_ids` - Comma-separated accounts to read together, 1 to 50, each prefixed `biz_`. Use it in place of `account_id`.
    /// * `user_id` - User to read, prefixed `user_`, for a metric that measures a user. Use it in place of `account_id`.
    /// * `period` - Period to read, up to now. Use a number of days such as `30d`, or `mtd`, `qtd` or `ytd`. Defaults to `30d`.
    /// * `from` - Start of the period, as an ISO 8601 date or timestamp. Use it with `to` in place of `period`.
    /// * `to` - End of the period, as an ISO 8601 date or timestamp. The period stops before this time.
    /// * `compare_to` - Adds a second period. `previous_period` is the period of the same length before. `previous_year` is the same period one year before.
    /// * `breakdown_by` - Property that splits the answer into one row for each value, such as `source`. Each metric must have the property. A property also filters the answer: pass its key with a comma-separated list of values.
    ///
    /// | Property | Description |
    /// | --- | --- |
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
    /// * `window` - Trailing span that each value includes, such as `30d`. Each metric must have the window.
    /// * `aggregation` - How each metric becomes one value over the period. Defaults to the first aggregation of each metric.
    /// * `interval` - Interval that `aggregation=average` divides by, such as `day`. Required with `average`. Not used with other aggregations.
    /// * `order` - Metric that ranks the rows, by its value in the first period. Defaults to the first metric.
    /// * `direction` - Direction of the ranking. Defaults to `desc`.
    /// * `first` - Number of results to return from the start of the range.
    /// * `after` - Return results after this cursor. Use `page_info.end_cursor` from the previous response to fetch the next page.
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
    ///         .build(
    ///             &StatsReportsBuildQueryRequest {
    ///                 metrics: "metrics".to_string(),
    ///                 mode: None,
    ///                 account_id: None,
    ///                 account_ids: None,
    ///                 user_id: None,
    ///                 period: None,
    ///                 from: None,
    ///                 to: None,
    ///                 compare_to: None,
    ///                 breakdown_by: None,
    ///                 window: None,
    ///                 aggregation: None,
    ///                 interval: None,
    ///                 order: None,
    ///                 direction: None,
    ///                 first: None,
    ///                 after: None,
    ///             },
    ///             None,
    ///         )
    ///         .await;
    /// }
    /// ```
    pub async fn build(
        &self,
        request: &StatsReportsBuildQueryRequest,
        options: Option<RequestOptions>,
    ) -> Result<BuildReportsResponse, ApiError> {
        let options = {
            let mut o = options.unwrap_or_default();
            o.additional_headers
                .entry("Api-Version-Date".to_string())
                .or_insert_with(|| "2026-12-03-3".to_string());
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
                QueryBuilder::new()
                    .string("metrics", request.metrics.clone())
                    .serialize("mode", request.mode.clone())
                    .string("account_id", request.account_id.clone())
                    .string("account_ids", request.account_ids.clone())
                    .string("user_id", request.user_id.clone())
                    .string("period", request.period.clone())
                    .string("from", request.from.clone())
                    .string("to", request.to.clone())
                    .serialize("compare_to", request.compare_to.clone())
                    .string("breakdown_by", request.breakdown_by.clone())
                    .string("window", request.window.clone())
                    .serialize("aggregation", request.aggregation.clone())
                    .string("interval", request.interval.clone())
                    .string("order", request.order.clone())
                    .serialize("direction", request.direction.clone())
                    .int("first", request.first.clone())
                    .string("after", request.after.clone())
                    .build(),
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
                .or_insert_with(|| "2026-12-03-3".to_string());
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

    /// Retrieves payments across all of Whop for up to four windows at once. Pass `breakdown_by` to split them by business type, industry type, product category, account country, or customer country. The report covers the whole platform, so it takes no `account_id`. Public mode requires no authentication.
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
                .or_insert_with(|| "2026-12-03-3".to_string());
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
