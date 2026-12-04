use crate::api::*;
use crate::{ApiError, ClientConfig, HttpClient, QueryBuilder, RequestOptions};
use reqwest::Method;

pub struct CohortsClient {
    pub http_client: HttpClient,
}

impl CohortsClient {
    pub fn new(config: ClientConfig) -> Result<Self, ApiError> {
        Ok(Self {
            http_client: HttpClient::new(config.clone())?,
        })
    }

    /// Builds cohorts of the metrics you name. A cohort is the owners whose anchor falls in the same interval. Each point is the value of the cohort at one age. An age is a whole interval since the start of the cohort. List the anchors and intervals of each metric with `GET /stats`.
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
    /// * `user_id` - User to read, prefixed `user_`, for a metric that measures a user. Use it in place of `account_id`.
    /// * `period` - Period to read, up to now. Use a number of days such as `30d`, or `mtd`, `qtd` or `ytd`. Defaults to `30d`.
    /// * `from` - Start of the period, as an ISO 8601 date or timestamp. Use it with `to` in place of `period`.
    /// * `to` - End of the period, as an ISO 8601 date or timestamp. The period stops before this time.
    /// * `anchor` - Event that puts an owner in a cohort, such as `first_network_volume_usd`. Each metric must have the anchor in `cohort_anchors`.
    /// * `interval` - Length of each cohort and of each age. Each metric must have the interval for the anchor.
    /// * `ages` - Comma-separated ages to return, 1 to 120 whole numbers that increase, such as `0,1,2,3,6`. Defaults to every age the cohorts have reached.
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
    ///         .cohorts
    ///         .build(
    ///             &StatsCohortsBuildQueryRequest {
    ///                 metrics: "metrics".to_string(),
    ///                 anchor: "first_network_volume_usd".to_string(),
    ///                 interval: BuildCohortsRequestInterval::Day,
    ///                 ages: Some("0,1,2,3,6".to_string()),
    ///                 mode: None,
    ///                 account_id: None,
    ///                 user_id: None,
    ///                 period: None,
    ///                 from: None,
    ///                 to: None,
    ///             },
    ///             None,
    ///         )
    ///         .await;
    /// }
    /// ```
    pub async fn build(
        &self,
        request: &StatsCohortsBuildQueryRequest,
        options: Option<RequestOptions>,
    ) -> Result<BuildCohortsResponse, ApiError> {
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
                "stats/cohorts",
                None,
                QueryBuilder::new()
                    .string("metrics", request.metrics.clone())
                    .serialize("mode", request.mode.clone())
                    .string("account_id", request.account_id.clone())
                    .string("user_id", request.user_id.clone())
                    .string("period", request.period.clone())
                    .string("from", request.from.clone())
                    .string("to", request.to.clone())
                    .string("anchor", request.anchor.clone())
                    .serialize("interval", Some(request.interval.clone()))
                    .string("ages", request.ages.clone())
                    .build(),
                options,
            )
            .await
    }
}
