use crate::api::*;
use crate::{ApiError, ClientConfig, HttpClient, QueryBuilder, RequestOptions};
use reqwest::Method;

pub struct TimeSeriesClient {
    pub http_client: HttpClient,
}

impl TimeSeriesClient {
    pub fn new(config: ClientConfig) -> Result<Self, ApiError> {
        Ok(Self {
            http_client: HttpClient::new(config.clone())?,
        })
    }

    /// Retrieves a metric as a series of points over a time range for an account or user. For an aggregate that is not bucketed over time, use a report from `GET /stats/reports`. The `market_prices` metric and `mode=public` reads are public and require no authentication. Each metric takes its own scope: most need `stats:read`, the earnings, markup revenue and `platform_markup_amount` metrics need `company:balance:read`, `markup_earning_estimate` needs `company:update_child_fees`, `ad_delivery`, `ad_campaign_score`, `people` and `events` also accept `ad_campaign:read`, and `cashback` and `cashback_qualified_spend` also accept `payout:account:read`.
    ///
    /// # Arguments
    ///
    /// * `metric` - The metric to retrieve, for example `net_revenue`. The Stats overview lists every metric key. The metric sets the unit and the properties you can filter or break down by.
    /// * `account_id` - Account this query concerns, prefixed `biz_`, or `platform` for all of Whop.
    /// * `user_id` - The user this query concerns, for example user_AbC123. Available on metrics that support user subjects, such as account_balance.
    /// * `from` - Start of the range — a date (YYYY-MM-DD), expanded to the start of that day, or an ISO 8601 timestamp (for example 2026-07-16T16:37:00Z), used exactly.
    /// * `to` - End of the range — a date (YYYY-MM-DD), expanded to the end of that day, or an ISO 8601 timestamp (for example 2026-07-17T16:37:00Z), used exactly. Funnel entry ranges cannot exceed 90 days.
    /// * `interval` - How wide each point is. Defaults to day. Snapshot metrics are day-only. Funnels support at most 2,000 first-entry cohort buckets.
    /// * `breakdown_by` - Split the metric out by one of its properties — each point gets a breakdown array. For example breakdown_by=currency returns an entry for usd, an entry for eur, and so on. Funnels use a property of the first matched event, with at most 300 groups. experiment_id and variant require an exposure as step 1. For funnel source breakdowns, steps[1][source]=whop:* groups by campaign, whop:<campaign>:* by ad group, and whop:<campaign>:<group>:* by ad. See the metric catalog for supported breakdowns.
    /// * `convert_to` - Display currency for money metrics — every amount is converted into this ISO currency using the exchange rate on each period's date. Defaults to usd. For the ads metrics (ad_spend, ad_delivery), pass the account's ads reporting currency to match the ad entity endpoints. On transaction metrics, it is ignored when you filter or break down by currency (those report the original transaction currency, unconverted).
    /// * `currency` - Select the source currency or asset on metrics that list currency. For transaction metrics, for example currency=eur, values are reported without conversion. For market_prices, use btc or xaut and convert_to=usd. Pair with breakdown_by=currency to split a metric by currency.
    /// * `time_zone` - IANA time zone to bucket the series in, for example America/New_York. Defaults to UTC. Not accepted by snapshot metrics, which are UTC only.
    /// * `payment_method` - Filter to a single payment method, for example card or crypto. Available on metrics that list payment_method.
    /// * `card_network` - Filter to a single card brand, for example visa. A refinement of payment_method=card. Available on metrics that list card_network.
    /// * `dispute_reason` - Filter disputes to a normalized reason, for example product_not_received. Pair with breakdown_by=dispute_reason to split dispute counts by reason.
    /// * `source` - Filter to a single GMV source, for example payments — or, on the traffic metrics, a visit source (whop_ads, direct, or a utm_source value). Pair with breakdown_by=source to split by source. Available on metrics that list source.
    /// * `hostname` - Filter traffic metrics to one website hostname, for example shop.example.com. On the events and people metrics, comma-separated hostnames match any listed hostname. Pair with breakdown_by=hostname to split by website.
    /// * `page` - Filter traffic metrics to one page — a hostname plus normalized path, for example shop.example.com/pricing. Pair with breakdown_by=page to split by page.
    /// * `device_type` - Filter traffic metrics to one device type: desktop, mobile, tablet, or unknown. Pair with breakdown_by=device_type to split by device.
    /// * `country_code` - Filter traffic metrics to one visitor country (uppercase ISO 3166-1 alpha-2, for example US). Pair with breakdown_by=country_code to split by country.
    /// * `event_name` - Filter the events metric to one tracked event name, for example pixel.page or pixel.custom. Pair with breakdown_by=event_name to split by event.
    /// * `event_type` - Filter the events metric to a canonical group of events: page_view (pixel page views plus whop.com store views), checkout_start (hosted and embedded checkout views), or other. Pair with breakdown_by=event_type to split by group.
    /// * `custom_name` - Filter the events metric to one merchant-defined custom event name. Only valid alongside event_name=pixel.custom. Pair with breakdown_by=custom_name to split custom events by name.
    /// * `segment` - Filter to a single wallet-balance segment, for example available. Pair with breakdown_by=segment to split the balance. Available on metrics that list segment.
    /// * `category` - Filter to a single balance-activity category, for example payments. Pair with breakdown_by=category to split the activity. Available on metrics that list category.
    /// * `merchant` - Filter to a single cashback merchant bucket, for example whop-ads. Pair with breakdown_by=merchant to split cashback by merchant. Available on metrics that list merchant.
    /// * `fee_type` - Filter to a single fee type. Pair with breakdown_by=fee_type to split fees by type. Available on metrics that list fee_type.
    /// * `product` - Filter to a single product (access pass id), for example prod_AbC123. Pair with breakdown_by=product. Available on metrics that list product.
    /// * `status` - Filter to a single membership status. Pair with breakdown_by=status. Available on metrics that list status.
    /// * `access_level` - Filter to a single access level. Pair with breakdown_by=access_level. Available on metrics that list access_level.
    /// * `most_recent_action` - Filter to a single most-recent member action. Pair with breakdown_by=most_recent_action. Available on metrics that list most_recent_action.
    /// * `referred_user_id` - Filter a referral metric to the businesses attributed to one person you referred, for example user_AbC123. Available on metrics that list referred_user_id.
    /// * `ad_campaign_ids` - Ad campaign ids (adcamp_...) to scope the report to; stats are summed across them. Available on metrics that list ad_campaign_ids.
    /// * `ad_group_ids` - Ad group ids (adgrp_...) to scope the report to; stats are summed across them. Available on metrics that list ad_group_ids.
    /// * `ad_ids` - Ad ids (ad_...) to scope the report to; stats are summed across them. Available on metrics that list ad_ids.
    /// * `snapshot_window` - Window used by a snapshot metric. Ordinary snapshots accept 30d as their trailing activity window. Cohorted dispute metrics accept 7d or 28d as the sales-transaction pool; their attribution window is fixed in the metric name. Card network program metrics accept 7d, 14d, 28d, or 56d. Each metric lists its accepted values in the catalog.
    /// * `event` - Filter the events metric to one or more full event names, for example payment.completed or pixel.lead. Comma-separated names match any listed event. Use group_by=event for separate groups. Available on metrics that list event.
    /// * `business_type` - Filter to one business type, for example `education`. Pair with `breakdown_by=business_type` to split by business type. Available on metrics that list `business_type`.
    /// * `industry_type` - Filter to one industry type, for example `options_trading`. Pair with `breakdown_by=industry_type` to split by industry type. Available on metrics that list `industry_type`.
    /// * `product_category` - Filter to one product category, for example `algo_trading_program`. Pair with `breakdown_by=product_category` to split by product category. Available on metrics that list `product_category`.
    /// * `account_country` - Filter to accounts located in one country, as an ISO 3166-1 alpha-2 code such as `US`. Pair with `breakdown_by=account_country` to split by account country. Available on metrics that list `account_country`.
    /// * `issuer` - Filter to one card-issuing bank, named as the processor reports it, for example JPMORGAN CHASE BANK N A, or unknown for payments with no reported bank. Available on metrics that list issuer.
    /// * `webhook_id` - The webhook to count deliveries for, for example hook_AbC123. Required by webhook_deliveries, and must belong to account_id or one of its apps.
    /// * `conversion_window` - Funnel only. Time allowed from the first event to the final event: integer minutes, hours, or days, up to 30d.
    /// * `mature_only` - Funnel only. Include only entrants whose full conversion window has elapsed. Required for confidence intervals and comparisons.
    /// * `steps` - Funnel only. Required when metric=funnel. 2 to 10 ordered events per person, as consecutive one-based bracket parameters such as `steps[1][event]=pixel.page&steps[1][page]=/pricing*&steps[2][event]=payment.completed`. Values are scalar strings, never JSON. A person's first step 1 match inside `from`/`to` anchors their cohort, breakdown, and conversion window; later matches do not restart it. Other events may occur between steps, and conversions may land after `to`. For an experiment funnel, make `experiment.exposure` step 1 and pass `breakdown_by=variant`.
    /// * `compare_to` - Funnel only. The breakdown value to use as baseline for whole-window final conversion. Requires breakdown_by and mature_only=true. Defaults confidence_level to 0.95. Also returns all_entrant_totals, which include entrants whose conversion window has not elapsed yet. Comparisons are left out until the baseline has mature entrants.
    /// * `confidence_level` - Funnel only. Confidence level for whole-window final conversion intervals, for example 0.95. Requires mature_only=true. Exposure steps must each filter one user- or visitor-randomized experiment.
    /// * `contactable` - People metric only: contactable equals this value. Applies to the current person profile for every time bucket. LTV and AOV are in USD. Not accepted by the Events metric.
    /// * `has_purchased` - People metric only: has_purchased equals this value. Applies to the current person profile for every time bucket. LTV and AOV are in USD. Not accepted by the Events metric.
    /// * `first_seen_after` - People metric only: first_seen_at greater than or equal this value. Applies to the current person profile for every time bucket. LTV and AOV are in USD. Not accepted by the Events metric.
    /// * `first_seen_before` - People metric only: first_seen_at less than this value. Applies to the current person profile for every time bucket. LTV and AOV are in USD. Not accepted by the Events metric.
    /// * `last_seen_after` - People metric only: last_seen_at greater than or equal this value. Applies to the current person profile for every time bucket. LTV and AOV are in USD. Not accepted by the Events metric.
    /// * `last_seen_before` - People metric only: last_seen_at less than this value. Applies to the current person profile for every time bucket. LTV and AOV are in USD. Not accepted by the Events metric.
    /// * `first_seen_within_days` - People metric only: first_seen_at within this many days of now. Applies to the current person profile for every time bucket. LTV and AOV are in USD. Not accepted by the Events metric.
    /// * `last_seen_within_days` - People metric only: last_seen_at within this many days of now. Applies to the current person profile for every time bucket. LTV and AOV are in USD. Not accepted by the Events metric.
    /// * `known` - People metric only: known equals this value. Applies to the current person profile for every time bucket. LTV and AOV are in USD. Not accepted by the Events metric.
    /// * `has_email` - People metric only: has_email equals this value. Applies to the current person profile for every time bucket. LTV and AOV are in USD. Not accepted by the Events metric.
    /// * `has_phone` - People metric only: has_phone equals this value. Applies to the current person profile for every time bucket. LTV and AOV are in USD. Not accepted by the Events metric.
    /// * `ltv_gt` - People metric only: ltv greater than this value. Applies to the current person profile for every time bucket. LTV and AOV are in USD. Not accepted by the Events metric.
    /// * `ltv_gte` - People metric only: ltv greater than or equal this value. Applies to the current person profile for every time bucket. LTV and AOV are in USD. Not accepted by the Events metric.
    /// * `ltv_lt` - People metric only: ltv less than this value. Applies to the current person profile for every time bucket. LTV and AOV are in USD. Not accepted by the Events metric.
    /// * `ltv_lte` - People metric only: ltv less than or equal this value. Applies to the current person profile for every time bucket. LTV and AOV are in USD. Not accepted by the Events metric.
    /// * `aov_gt` - People metric only: aov greater than this value. Applies to the current person profile for every time bucket. LTV and AOV are in USD. Not accepted by the Events metric.
    /// * `aov_gte` - People metric only: aov greater than or equal this value. Applies to the current person profile for every time bucket. LTV and AOV are in USD. Not accepted by the Events metric.
    /// * `aov_lt` - People metric only: aov less than this value. Applies to the current person profile for every time bucket. LTV and AOV are in USD. Not accepted by the Events metric.
    /// * `aov_lte` - People metric only: aov less than or equal this value. Applies to the current person profile for every time bucket. LTV and AOV are in USD. Not accepted by the Events metric.
    /// * `purchase_count_gt` - People metric only: purchase_count greater than this value. Applies to the current person profile for every time bucket. LTV and AOV are in USD. Not accepted by the Events metric.
    /// * `purchase_count_gte` - People metric only: purchase_count greater than or equal this value. Applies to the current person profile for every time bucket. LTV and AOV are in USD. Not accepted by the Events metric.
    /// * `purchase_count_lt` - People metric only: purchase_count less than this value. Applies to the current person profile for every time bucket. LTV and AOV are in USD. Not accepted by the Events metric.
    /// * `purchase_count_lte` - People metric only: purchase_count less than or equal this value. Applies to the current person profile for every time bucket. LTV and AOV are in USD. Not accepted by the Events metric.
    /// * `event_count_gt` - People metric only: event_count greater than this value. Applies to the current person profile for every time bucket. LTV and AOV are in USD. Not accepted by the Events metric.
    /// * `event_count_gte` - People metric only: event_count greater than or equal this value. Applies to the current person profile for every time bucket. LTV and AOV are in USD. Not accepted by the Events metric.
    /// * `event_count_lt` - People metric only: event_count less than this value. Applies to the current person profile for every time bucket. LTV and AOV are in USD. Not accepted by the Events metric.
    /// * `event_count_lte` - People metric only: event_count less than or equal this value. Applies to the current person profile for every time bucket. LTV and AOV are in USD. Not accepted by the Events metric.
    /// * `referring_account_id` - Read a referral metric for a business instead of the caller: the referrals its team members made, past members included, for example biz_AbC123. Requires company:basic:read on that business and cannot be combined with user_id. Available on metrics that list referring_account_id.
    /// * `team_lead_id` - Read a partner metric for a team lead and everyone under them in today's org chart, for example user_AbC123. Comma-separate up to 20 leads to read their teams together: a team inside another listed team counts once, and in an organization each team's earnings count at its own lead's share. Needs referring_account_id or a global query. As breakdown_by=team_lead_id, figures sit under the highest lead above the partner who earned them, so each group matches that lead's team_lead_id filter and the groups add up to the total. With team_lead_id set, or for a caller who reads only their own team, the groups are the leads under that person, who keeps the rest. Anyone with no lead is in a null group. Available on metrics that list team_lead_id.
    /// * `activity` - On partner_reps, all counts the period's roster, earning counts those who earned in the period, and not_earning counts the roster minus them. On the other partner metrics, earning keeps the figures of the people partner_reps counts as earning over the whole range and not_earning keeps the figures of everyone else; those need referring_account_id or a global query. Defaults to all. Available on metrics that list activity.
    /// * `earning_partner_id` - User ID of one partner, prefixed `user_`. The metric keeps only the figures credited to that partner. On payout metrics, it also keeps the payouts of deals they were added to. Use it with `referring_account_id` on metrics that list both. Available on metrics that list `earning_partner_id`.
    /// * `first_sale_after` - Start of a range for the first paid sale of a referred business, as an ISO 8601 timestamp, for example `2026-01-01T00:00:00Z`. The metric keeps only the figures of referred businesses whose first paid sale is after this time. A paid sale counts only when its amount is above zero. Available on metrics that list `first_sale_after`.
    /// * `first_sale_before` - End of a range for the first paid sale of a referred business, as an ISO 8601 timestamp, for example `2026-02-01T00:00:00Z`. The metric keeps only the figures of referred businesses whose first paid sale is before this time. Available on metrics that list `first_sale_before`.
    /// * `income_source` - Comma-separated list of income sources to keep, for example `sales,ad_spend`. The metric counts only payouts from the listed sources. Available on metrics that list `income_source`.
    /// * `breakdown_limit` - With a single breakdown_by, keep this many groups with the highest whole-range values. Every other group folds into one entry named other. A rate or an average ranks its groups by the deals it divides by. The other entry is measured from the underlying rows, so a distinct count or a rate stays exact rather than being added up from groups.
    /// * `mode` - Whose figures the metric reads, one of the modes the metric lists. `global` reads all of Whop and takes no account_id. `public` reads the figures of Whop that are shown in public, and takes no account_id. Without it, the metric reads the account or user named.
    /// * `account_ids` - Business ids (biz_...) to scope the series to. The series sums their figures. On a metric that lists account as a breakdown, it replaces account_id and takes at most 50 ids. On such a metric, breakdown_by=account returns an entry for each id. Available on metrics that list account_ids. With a mode other than `owner`, `global` and `public`, it is used with account_id. It keeps only these accounts inside the mode. An account that is not inside the mode adds nothing. It cannot be combined with `global` or `public`.
    /// * `runner_ids` - Runner user ids (user_...) to scope the series to; the series sums the figures of the campaigns they hold. Available on metrics that list runner_ids.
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
    ///         .time_series
    ///         .retrieve(
    ///             &"metric".to_string(),
    ///             &StatsTimeSeriesRetrieveQueryRequest {
    ///                 from: "from".to_string(),
    ///                 to: "to".to_string(),
    ///                 ad_campaign_ids: vec![Some("adcamp_xxxxxxxxxxxxxx".to_string())],
    ///                 ad_group_ids: vec![Some("adgrp_xxxxxxxxxxxxxx".to_string())],
    ///                 ad_ids: vec![Some("ad_xxxxxxxxxxxxxx".to_string())],
    ///                 account_ids: vec![Some("biz_xxxxxxxxxxxxxx".to_string())],
    ///                 runner_ids: vec![Some("user_xxxxxxxxxxxxxx".to_string())],
    ///                 account_id: None,
    ///                 user_id: None,
    ///                 interval: None,
    ///                 breakdown_by: None,
    ///                 convert_to: None,
    ///                 currency: None,
    ///                 time_zone: None,
    ///                 payment_method: None,
    ///                 card_network: None,
    ///                 dispute_reason: None,
    ///                 source: None,
    ///                 hostname: None,
    ///                 page: None,
    ///                 device_type: None,
    ///                 country_code: None,
    ///                 event_name: None,
    ///                 event_type: None,
    ///                 custom_name: None,
    ///                 segment: None,
    ///                 category: None,
    ///                 merchant: None,
    ///                 fee_type: None,
    ///                 product: None,
    ///                 status: None,
    ///                 access_level: None,
    ///                 most_recent_action: None,
    ///                 referred_user_id: None,
    ///                 snapshot_window: None,
    ///                 event: None,
    ///                 business_type: None,
    ///                 industry_type: None,
    ///                 product_category: None,
    ///                 account_country: None,
    ///                 issuer: None,
    ///                 webhook_id: None,
    ///                 conversion_window: None,
    ///                 mature_only: None,
    ///                 steps: None,
    ///                 compare_to: None,
    ///                 confidence_level: None,
    ///                 contactable: None,
    ///                 has_purchased: None,
    ///                 first_seen_after: None,
    ///                 first_seen_before: None,
    ///                 last_seen_after: None,
    ///                 last_seen_before: None,
    ///                 first_seen_within_days: None,
    ///                 last_seen_within_days: None,
    ///                 known: None,
    ///                 has_email: None,
    ///                 has_phone: None,
    ///                 ltv_gt: None,
    ///                 ltv_gte: None,
    ///                 ltv_lt: None,
    ///                 ltv_lte: None,
    ///                 aov_gt: None,
    ///                 aov_gte: None,
    ///                 aov_lt: None,
    ///                 aov_lte: None,
    ///                 purchase_count_gt: None,
    ///                 purchase_count_gte: None,
    ///                 purchase_count_lt: None,
    ///                 purchase_count_lte: None,
    ///                 event_count_gt: None,
    ///                 event_count_gte: None,
    ///                 event_count_lt: None,
    ///                 event_count_lte: None,
    ///                 referring_account_id: None,
    ///                 team_lead_id: None,
    ///                 activity: None,
    ///                 earning_partner_id: None,
    ///                 first_sale_after: None,
    ///                 first_sale_before: None,
    ///                 income_source: None,
    ///                 breakdown_limit: None,
    ///                 mode: None,
    ///             },
    ///             None,
    ///         )
    ///         .await;
    /// }
    /// ```
    pub async fn retrieve(
        &self,
        metric: &str,
        request: &StatsTimeSeriesRetrieveQueryRequest,
        options: Option<RequestOptions>,
    ) -> Result<RetrieveTimeSeriesResponse, ApiError> {
        let options = {
            let mut o = options.unwrap_or_default();
            o.additional_headers
                .entry("Api-Version-Date".to_string())
                .or_insert_with(|| "2026-12-08-5".to_string());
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
                &format!("stats/time_series/{}", metric),
                None,
                QueryBuilder::new()
                    .string("account_id", request.account_id.clone())
                    .string("user_id", request.user_id.clone())
                    .string("from", request.from.clone())
                    .string("to", request.to.clone())
                    .serialize("interval", request.interval.clone())
                    .string("breakdown_by", request.breakdown_by.clone())
                    .string("convert_to", request.convert_to.clone())
                    .string("currency", request.currency.clone())
                    .string("time_zone", request.time_zone.clone())
                    .string("payment_method", request.payment_method.clone())
                    .string("card_network", request.card_network.clone())
                    .string("dispute_reason", request.dispute_reason.clone())
                    .string("source", request.source.clone())
                    .string("hostname", request.hostname.clone())
                    .string("page", request.page.clone())
                    .string("device_type", request.device_type.clone())
                    .string("country_code", request.country_code.clone())
                    .string("event_name", request.event_name.clone())
                    .serialize("event_type", request.event_type.clone())
                    .string("custom_name", request.custom_name.clone())
                    .string("segment", request.segment.clone())
                    .string("category", request.category.clone())
                    .string("merchant", request.merchant.clone())
                    .string("fee_type", request.fee_type.clone())
                    .string("product", request.product.clone())
                    .string("status", request.status.clone())
                    .string("access_level", request.access_level.clone())
                    .string("most_recent_action", request.most_recent_action.clone())
                    .string("referred_user_id", request.referred_user_id.clone())
                    .string_array("ad_campaign_ids", request.ad_campaign_ids.clone())
                    .string_array("ad_group_ids", request.ad_group_ids.clone())
                    .string_array("ad_ids", request.ad_ids.clone())
                    .serialize("snapshot_window", request.snapshot_window.clone())
                    .string("event", request.event.clone())
                    .string("business_type", request.business_type.clone())
                    .string("industry_type", request.industry_type.clone())
                    .string("product_category", request.product_category.clone())
                    .string("account_country", request.account_country.clone())
                    .string("issuer", request.issuer.clone())
                    .string("webhook_id", request.webhook_id.clone())
                    .string("conversion_window", request.conversion_window.clone())
                    .bool("mature_only", request.mature_only.clone())
                    .serialize("steps", request.steps.clone())
                    .string("compare_to", request.compare_to.clone())
                    .float("confidence_level", request.confidence_level.clone())
                    .bool("contactable", request.contactable.clone())
                    .bool("has_purchased", request.has_purchased.clone())
                    .datetime("first_seen_after", request.first_seen_after.clone())
                    .datetime("first_seen_before", request.first_seen_before.clone())
                    .datetime("last_seen_after", request.last_seen_after.clone())
                    .datetime("last_seen_before", request.last_seen_before.clone())
                    .int(
                        "first_seen_within_days",
                        request.first_seen_within_days.clone(),
                    )
                    .int(
                        "last_seen_within_days",
                        request.last_seen_within_days.clone(),
                    )
                    .bool("known", request.known.clone())
                    .bool("has_email", request.has_email.clone())
                    .bool("has_phone", request.has_phone.clone())
                    .float("ltv_gt", request.ltv_gt.clone())
                    .float("ltv_gte", request.ltv_gte.clone())
                    .float("ltv_lt", request.ltv_lt.clone())
                    .float("ltv_lte", request.ltv_lte.clone())
                    .float("aov_gt", request.aov_gt.clone())
                    .float("aov_gte", request.aov_gte.clone())
                    .float("aov_lt", request.aov_lt.clone())
                    .float("aov_lte", request.aov_lte.clone())
                    .float("purchase_count_gt", request.purchase_count_gt.clone())
                    .float("purchase_count_gte", request.purchase_count_gte.clone())
                    .float("purchase_count_lt", request.purchase_count_lt.clone())
                    .float("purchase_count_lte", request.purchase_count_lte.clone())
                    .float("event_count_gt", request.event_count_gt.clone())
                    .float("event_count_gte", request.event_count_gte.clone())
                    .float("event_count_lt", request.event_count_lt.clone())
                    .float("event_count_lte", request.event_count_lte.clone())
                    .string("referring_account_id", request.referring_account_id.clone())
                    .string("team_lead_id", request.team_lead_id.clone())
                    .serialize("activity", request.activity.clone())
                    .string("earning_partner_id", request.earning_partner_id.clone())
                    .string("first_sale_after", request.first_sale_after.clone())
                    .string("first_sale_before", request.first_sale_before.clone())
                    .string("income_source", request.income_source.clone())
                    .int("breakdown_limit", request.breakdown_limit.clone())
                    .serialize("mode", request.mode.clone())
                    .string_array("account_ids", request.account_ids.clone())
                    .string_array("runner_ids", request.runner_ids.clone())
                    .build(),
                options,
            )
            .await
    }

    /// Builds a time series of the metric in the path and any `additional_metrics`. Each period has one row for each interval. With `breakdown_by`, each period has one row for each interval and value of the property. To get one value for each metric over the period, use `GET /stats/{metric}/reports`.
    ///
    /// # Arguments
    ///
    /// * `metric` - Key of the primary metric to read. List the metrics with `GET /stats`.
    ///
    /// | Metric | Description |
    /// | --- | --- |
    /// | `ad_spend_usd` | Ad spend in US dollars, as each business is charged it. With mode=global, across Whop. |
    /// | `fees_usd` | Fees in US dollars, by ledger posting date. For an account, fees Whop charges that account. With mode=platforms, total fees Whop charges the platform's businesses. With mode=global, Whop's processor and payment fee costs. Costs without a linked payment remain unattributed and are included in global totals. |
    /// | `gmv_usd` | Gross merchandise value in US dollars, from the ledger. It counts payments into the balance of a business and passthrough GMV, less reversals. With mode=global or mode=public, across Whop. Without a mode, of the account named. |
    /// | `gross_profit_usd` | Whop's gross profit in US dollars, from the ledger. It is Whop's income less its costs, without FX gains and losses. A cost counts when its payment settles, so the last few days are too high until their costs count. With mode=global, across Whop. With mode=partners and account_id, of the businesses that the team of that partner organization referred. It counts each referred business from the UTC day the organization first referred it, also after the referral expires. |
    /// | `income_usd` | Whop's own income in US dollars, from the ledger. It is the signed sum of the ledger lines that Whop books as income. With mode=global, across Whop. With mode=partners and account_id, of the businesses that the team of that partner organization referred. It counts each referred business from the UTC day the organization first referred it, also after the referral expires. |
    /// | `member_count` | Number of members of the account, without drafted members. By `metadata_key`, the number of the account's newest 50,000 members that have each metadata key, for at most 500 keys. Filtered by `metadata_key`, the number of those newest members that have at least one of the keys. |
    /// | `network_volume_usd` | Network volume in US dollars. With mode=global, across Whop. With mode=platforms and account_id, of the connected accounts of that platform. With mode=partners and account_id, of the businesses that the team of that partner organization referred. It counts each referred business from the UTC day the organization first referred it, also after the referral expires. Without a mode, of the account named. |
    /// | `partners_payouts_usd` | What partners are paid on businesses' sales and other income, in US dollars, at the time each payout was created. A payout counts at its projected amount until it settles, then at the amount paid. It counts first tier, second tier, blueprint and deal participant payouts that are awaiting settlement, pending or completed, commission advances included. With mode=global, across Whop. With mode=partners and account_id, the payouts credited to that partner organization, each under the business it was earned on or that business's parent. |
    /// * `additional_metrics` - Comma-separated keys of additional metrics to read alongside `metric`. A request can read at most 10 metrics in total, including `metric`.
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
    /// | `account` | Business that the figures came from, prefixed `biz_`. Figures of users, and figures that came from no business, have no account. |
    /// | `account_country` | Country of the account. |
    /// | `business_type` | Business type of the account, such as `education`. |
    /// | `card_brand` | Card brand used for the payment, such as visa or amex. |
    /// | `card_funding` | Card funding type, such as credit, debit or prepaid. |
    /// | `card_segment` | Card segment reported by the provider, such as consumer or commercial. |
    /// | `category` | Category of the ledger line, such as `application_fee`. |
    /// | `customer_country` | Country of the customer who paid. |
    /// | `daily_budget_band` | Band of the daily budget of the ad campaign that spent, in US dollars, such as `100_250` or `no_daily_budget`. |
    /// | `industry_type` | Industry type of the account. Each industry type is in one business type. |
    /// | `member` | Member of the team of a partner organization, prefixed `mber_`. |
    /// | `metadata_key` | Key in the metadata of the records that a metric counts, such as members. |
    /// | `payment_attribution` | Whether a cost is linked to a payment (direct) or has no linked payment (unattributed). |
    /// | `product` | Product that was sold. |
    /// | `product_category` | Category of the product that was sold. |
    /// | `psp` | Processor account associated with the payment or fee. |
    /// | `source` | Kind of money movement, such as `payments`, `withdrawals` or `card_spend`. |
    /// | `status` | Status of the records a metric counts, such as `pending` or `completed`. |
    /// | `tier` | Partner tier of a payout: `first`, `second`, `blueprint` or `deal_participants`. |
    /// * `breakdown_limit` - With `breakdown_by`, how many values keep a row of their own: the largest by the metric over the period, from 1 to 500. The rest are summed into one more row, whose property has a `null` `id`. Takes one metric and no `compare_to`.
    /// * `window` - Trailing span that each value includes, such as `30d`. Each metric must have the window.
    /// * `interval` - Length of each row of the series. Each metric must have the interval.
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
    ///         .time_series
    ///         .build(
    ///             &"metric".to_string(),
    ///             &StatsTimeSeriesBuildQueryRequest {
    ///                 interval: BuildTimeSeriesRequestInterval::Hour,
    ///                 additional_metrics: None,
    ///                 mode: None,
    ///                 account_id: None,
    ///                 account_ids: None,
    ///                 user_id: None,
    ///                 period: None,
    ///                 from: None,
    ///                 to: None,
    ///                 compare_to: None,
    ///                 breakdown_by: None,
    ///                 breakdown_limit: None,
    ///                 window: None,
    ///             },
    ///             None,
    ///         )
    ///         .await;
    /// }
    /// ```
    pub async fn build(
        &self,
        metric: &str,
        request: &StatsTimeSeriesBuildQueryRequest,
        options: Option<RequestOptions>,
    ) -> Result<BuildTimeSeriesResponse, ApiError> {
        let options = {
            let mut o = options.unwrap_or_default();
            o.additional_headers
                .entry("Api-Version-Date".to_string())
                .or_insert_with(|| "2026-12-08-5".to_string());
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
                &format!("stats/{}/time_series", metric),
                None,
                QueryBuilder::new()
                    .string("additional_metrics", request.additional_metrics.clone())
                    .serialize("mode", request.mode.clone())
                    .string("account_id", request.account_id.clone())
                    .string("account_ids", request.account_ids.clone())
                    .string("user_id", request.user_id.clone())
                    .string("period", request.period.clone())
                    .string("from", request.from.clone())
                    .string("to", request.to.clone())
                    .serialize("compare_to", request.compare_to.clone())
                    .string("breakdown_by", request.breakdown_by.clone())
                    .int("breakdown_limit", request.breakdown_limit.clone())
                    .string("window", request.window.clone())
                    .serialize("interval", Some(request.interval.clone()))
                    .build(),
                options,
            )
            .await
    }
}
