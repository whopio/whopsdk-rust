pub use crate::prelude::*;

/// Query parameters for retrieve
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct StatsTimeSeriesRetrieveQueryRequest {
    /// Account this query concerns, prefixed `biz_`, or `platform` for all of Whop.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub account_id: Option<String>,
    /// The user this query concerns, for example user_AbC123. Available on metrics that support user subjects, such as account_balance.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub user_id: Option<String>,
    /// Start of the range — a date (YYYY-MM-DD), expanded to the start of that day, or an ISO 8601 timestamp (for example 2026-07-16T16:37:00Z), used exactly.
    #[serde(default)]
    pub from: String,
    /// End of the range — a date (YYYY-MM-DD), expanded to the end of that day, or an ISO 8601 timestamp (for example 2026-07-17T16:37:00Z), used exactly. Funnel entry ranges cannot exceed 90 days.
    #[serde(default)]
    pub to: String,
    /// How wide each point is. Defaults to day. Snapshot metrics are day-only. Funnels support at most 2,000 first-entry cohort buckets.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub interval: Option<RetrieveTimeSeriesRequestInterval>,
    /// Split the metric out by one of its properties — each point gets a breakdown array. For example breakdown_by=currency returns an entry for usd, an entry for eur, and so on. Funnels use a property of the first matched event, with at most 300 groups. experiment_id and variant require an exposure as step 1. For funnel source breakdowns, steps[1][source]=whop:* groups by campaign, whop:<campaign>:* by ad group, and whop:<campaign>:<group>:* by ad. See the metric catalog for supported breakdowns.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub breakdown_by: Option<String>,
    /// Display currency for money metrics — every amount is converted into this ISO currency using the exchange rate on each period's date. Defaults to usd. For the ads metrics (ad_spend, ad_delivery), pass the account's ads reporting currency to match the ad entity endpoints. On transaction metrics, it is ignored when you filter or break down by currency (those report the original transaction currency, unconverted).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub convert_to: Option<String>,
    /// Select the source currency or asset on metrics that list currency. For transaction metrics, for example currency=eur, values are reported without conversion. For market_prices, use btc or xaut and convert_to=usd. Pair with breakdown_by=currency to split a metric by currency.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub currency: Option<String>,
    /// IANA time zone to bucket the series in, for example America/New_York. Defaults to UTC. Not accepted by snapshot metrics, which are UTC only.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub time_zone: Option<String>,
    /// Filter to a single payment method, for example card or crypto. Available on metrics that list payment_method.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub payment_method: Option<String>,
    /// Filter to a single card brand, for example visa. A refinement of payment_method=card. Available on metrics that list card_network.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub card_network: Option<String>,
    /// Filter disputes to a normalized reason, for example product_not_received. Pair with breakdown_by=dispute_reason to split dispute counts by reason.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub dispute_reason: Option<String>,
    /// Filter to a single GMV source, for example payments — or, on the traffic metrics, a visit source (whop_ads, direct, or a utm_source value). Pair with breakdown_by=source to split by source. Available on metrics that list source.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub source: Option<String>,
    /// Filter traffic metrics to one website hostname, for example shop.example.com. On the events and people metrics, comma-separated hostnames match any listed hostname. Pair with breakdown_by=hostname to split by website.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub hostname: Option<String>,
    /// Filter traffic metrics to one page — a hostname plus normalized path, for example shop.example.com/pricing. Pair with breakdown_by=page to split by page.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub page: Option<String>,
    /// Filter traffic metrics to one device type: desktop, mobile, tablet, or unknown. Pair with breakdown_by=device_type to split by device.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub device_type: Option<String>,
    /// Filter traffic metrics to one visitor country (uppercase ISO 3166-1 alpha-2, for example US). Pair with breakdown_by=country_code to split by country.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub country_code: Option<String>,
    /// Filter the events metric to one tracked event name, for example pixel.page or pixel.custom. Pair with breakdown_by=event_name to split by event.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub event_name: Option<String>,
    /// Filter the events metric to a canonical group of events: page_view (pixel page views plus whop.com store views), checkout_start (hosted and embedded checkout views), or other. Pair with breakdown_by=event_type to split by group.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub event_type: Option<RetrieveTimeSeriesRequestEventType>,
    /// Filter the events metric to one merchant-defined custom event name. Only valid alongside event_name=pixel.custom. Pair with breakdown_by=custom_name to split custom events by name.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub custom_name: Option<String>,
    /// Filter to a single wallet-balance segment, for example available. Pair with breakdown_by=segment to split the balance. Available on metrics that list segment.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub segment: Option<String>,
    /// Filter to a single balance-activity category, for example payments. Pair with breakdown_by=category to split the activity. Available on metrics that list category.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub category: Option<String>,
    /// Filter to a single cashback merchant bucket, for example whop-ads. Pair with breakdown_by=merchant to split cashback by merchant. Available on metrics that list merchant.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub merchant: Option<String>,
    /// Filter to a single fee type. Pair with breakdown_by=fee_type to split fees by type. Available on metrics that list fee_type.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub fee_type: Option<String>,
    /// Filter to a single product (access pass id), for example prod_AbC123. Pair with breakdown_by=product. Available on metrics that list product.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub product: Option<String>,
    /// Filter to a single membership status. Pair with breakdown_by=status. Available on metrics that list status.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub status: Option<String>,
    /// Filter to a single access level. Pair with breakdown_by=access_level. Available on metrics that list access_level.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub access_level: Option<String>,
    /// Filter to a single most-recent member action. Pair with breakdown_by=most_recent_action. Available on metrics that list most_recent_action.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub most_recent_action: Option<String>,
    /// Filter a referral metric to the businesses attributed to one person you referred, for example user_AbC123. Available on metrics that list referred_user_id.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub referred_user_id: Option<String>,
    /// Ad campaign ids (adcamp_...) to scope the report to; stats are summed across them. Available on metrics that list ad_campaign_ids.
    #[serde(default)]
    pub ad_campaign_ids: Vec<Option<String>>,
    /// Ad group ids (adgrp_...) to scope the report to; stats are summed across them. Available on metrics that list ad_group_ids.
    #[serde(default)]
    pub ad_group_ids: Vec<Option<String>>,
    /// Ad ids (ad_...) to scope the report to; stats are summed across them. Available on metrics that list ad_ids.
    #[serde(default)]
    pub ad_ids: Vec<Option<String>>,
    /// Window used by a snapshot metric. Ordinary snapshots accept 30d as their trailing activity window. Cohorted dispute metrics accept 7d or 28d as the sales-transaction pool; their attribution window is fixed in the metric name. Card network program metrics accept 7d, 14d, 28d, or 56d. Each metric lists its accepted values in the catalog.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub snapshot_window: Option<RetrieveTimeSeriesRequestSnapshotWindow>,
    /// Filter the events metric to one or more full event names, for example payment.completed or pixel.lead. Comma-separated names match any listed event. Use group_by=event for separate groups. Available on metrics that list event.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub event: Option<String>,
    /// Filter to one business type, for example `education`. Pair with `breakdown_by=business_type` to split by business type. Available on metrics that list `business_type`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub business_type: Option<String>,
    /// Filter to one industry type, for example `options_trading`. Pair with `breakdown_by=industry_type` to split by industry type. Available on metrics that list `industry_type`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub industry_type: Option<String>,
    /// Filter to one product category, for example `algo_trading_program`. Pair with `breakdown_by=product_category` to split by product category. Available on metrics that list `product_category`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub product_category: Option<String>,
    /// Filter to accounts located in one country, as an ISO 3166-1 alpha-2 code such as `US`. Pair with `breakdown_by=account_country` to split by account country. Available on metrics that list `account_country`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub account_country: Option<String>,
    /// Filter to one card-issuing bank, named as the processor reports it, for example JPMORGAN CHASE BANK N A, or unknown for payments with no reported bank. Available on metrics that list issuer.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub issuer: Option<String>,
    /// The webhook to count deliveries for, for example hook_AbC123. Required by webhook_deliveries, and must belong to account_id or one of its apps.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub webhook_id: Option<String>,
    /// Funnel only. Time allowed from the first event to the final event: integer minutes, hours, or days, up to 30d.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub conversion_window: Option<String>,
    /// Funnel only. Include only entrants whose full conversion window has elapsed. Required for confidence intervals and comparisons.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub mature_only: Option<bool>,
    /// Funnel only. Required when metric=funnel. 2 to 10 ordered events per person, as consecutive one-based bracket parameters such as `steps[1][event]=pixel.page&steps[1][page]=/pricing*&steps[2][event]=payment.completed`. Values are scalar strings, never JSON. A person's first step 1 match inside `from`/`to` anchors their cohort, breakdown, and conversion window; later matches do not restart it. Other events may occur between steps, and conversions may land after `to`. For an experiment funnel, make `experiment.exposure` step 1 and pass `breakdown_by=variant`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub steps: Option<RetrieveTimeSeriesRequestSteps>,
    /// Funnel only. The breakdown value to use as baseline for whole-window final conversion. Requires breakdown_by and mature_only=true. Defaults confidence_level to 0.95. Also returns all_entrant_totals, which include entrants whose conversion window has not elapsed yet. Comparisons are left out until the baseline has mature entrants.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub compare_to: Option<String>,
    /// Funnel only. Confidence level for whole-window final conversion intervals, for example 0.95. Requires mature_only=true. Exposure steps must each filter one user- or visitor-randomized experiment.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers::option")]
    pub confidence_level: Option<f64>,
    /// People metric only: contactable equals this value. Applies to the current person profile for every time bucket. LTV and AOV are in USD. Not accepted by the Events metric.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub contactable: Option<bool>,
    /// People metric only: has_purchased equals this value. Applies to the current person profile for every time bucket. LTV and AOV are in USD. Not accepted by the Events metric.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub has_purchased: Option<bool>,
    /// People metric only: first_seen_at greater than or equal this value. Applies to the current person profile for every time bucket. LTV and AOV are in USD. Not accepted by the Events metric.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    #[serde(with = "crate::core::flexible_datetime::offset::option")]
    pub first_seen_after: Option<DateTime<FixedOffset>>,
    /// People metric only: first_seen_at less than this value. Applies to the current person profile for every time bucket. LTV and AOV are in USD. Not accepted by the Events metric.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    #[serde(with = "crate::core::flexible_datetime::offset::option")]
    pub first_seen_before: Option<DateTime<FixedOffset>>,
    /// People metric only: last_seen_at greater than or equal this value. Applies to the current person profile for every time bucket. LTV and AOV are in USD. Not accepted by the Events metric.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    #[serde(with = "crate::core::flexible_datetime::offset::option")]
    pub last_seen_after: Option<DateTime<FixedOffset>>,
    /// People metric only: last_seen_at less than this value. Applies to the current person profile for every time bucket. LTV and AOV are in USD. Not accepted by the Events metric.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    #[serde(with = "crate::core::flexible_datetime::offset::option")]
    pub last_seen_before: Option<DateTime<FixedOffset>>,
    /// People metric only: first_seen_at within this many days of now. Applies to the current person profile for every time bucket. LTV and AOV are in USD. Not accepted by the Events metric.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub first_seen_within_days: Option<i64>,
    /// People metric only: last_seen_at within this many days of now. Applies to the current person profile for every time bucket. LTV and AOV are in USD. Not accepted by the Events metric.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub last_seen_within_days: Option<i64>,
    /// People metric only: known equals this value. Applies to the current person profile for every time bucket. LTV and AOV are in USD. Not accepted by the Events metric.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub known: Option<bool>,
    /// People metric only: has_email equals this value. Applies to the current person profile for every time bucket. LTV and AOV are in USD. Not accepted by the Events metric.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub has_email: Option<bool>,
    /// People metric only: has_phone equals this value. Applies to the current person profile for every time bucket. LTV and AOV are in USD. Not accepted by the Events metric.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub has_phone: Option<bool>,
    /// People metric only: ltv greater than this value. Applies to the current person profile for every time bucket. LTV and AOV are in USD. Not accepted by the Events metric.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers::option")]
    pub ltv_gt: Option<f64>,
    /// People metric only: ltv greater than or equal this value. Applies to the current person profile for every time bucket. LTV and AOV are in USD. Not accepted by the Events metric.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers::option")]
    pub ltv_gte: Option<f64>,
    /// People metric only: ltv less than this value. Applies to the current person profile for every time bucket. LTV and AOV are in USD. Not accepted by the Events metric.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers::option")]
    pub ltv_lt: Option<f64>,
    /// People metric only: ltv less than or equal this value. Applies to the current person profile for every time bucket. LTV and AOV are in USD. Not accepted by the Events metric.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers::option")]
    pub ltv_lte: Option<f64>,
    /// People metric only: aov greater than this value. Applies to the current person profile for every time bucket. LTV and AOV are in USD. Not accepted by the Events metric.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers::option")]
    pub aov_gt: Option<f64>,
    /// People metric only: aov greater than or equal this value. Applies to the current person profile for every time bucket. LTV and AOV are in USD. Not accepted by the Events metric.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers::option")]
    pub aov_gte: Option<f64>,
    /// People metric only: aov less than this value. Applies to the current person profile for every time bucket. LTV and AOV are in USD. Not accepted by the Events metric.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers::option")]
    pub aov_lt: Option<f64>,
    /// People metric only: aov less than or equal this value. Applies to the current person profile for every time bucket. LTV and AOV are in USD. Not accepted by the Events metric.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers::option")]
    pub aov_lte: Option<f64>,
    /// People metric only: purchase_count greater than this value. Applies to the current person profile for every time bucket. LTV and AOV are in USD. Not accepted by the Events metric.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers::option")]
    pub purchase_count_gt: Option<f64>,
    /// People metric only: purchase_count greater than or equal this value. Applies to the current person profile for every time bucket. LTV and AOV are in USD. Not accepted by the Events metric.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers::option")]
    pub purchase_count_gte: Option<f64>,
    /// People metric only: purchase_count less than this value. Applies to the current person profile for every time bucket. LTV and AOV are in USD. Not accepted by the Events metric.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers::option")]
    pub purchase_count_lt: Option<f64>,
    /// People metric only: purchase_count less than or equal this value. Applies to the current person profile for every time bucket. LTV and AOV are in USD. Not accepted by the Events metric.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers::option")]
    pub purchase_count_lte: Option<f64>,
    /// People metric only: event_count greater than this value. Applies to the current person profile for every time bucket. LTV and AOV are in USD. Not accepted by the Events metric.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers::option")]
    pub event_count_gt: Option<f64>,
    /// People metric only: event_count greater than or equal this value. Applies to the current person profile for every time bucket. LTV and AOV are in USD. Not accepted by the Events metric.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers::option")]
    pub event_count_gte: Option<f64>,
    /// People metric only: event_count less than this value. Applies to the current person profile for every time bucket. LTV and AOV are in USD. Not accepted by the Events metric.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers::option")]
    pub event_count_lt: Option<f64>,
    /// People metric only: event_count less than or equal this value. Applies to the current person profile for every time bucket. LTV and AOV are in USD. Not accepted by the Events metric.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers::option")]
    pub event_count_lte: Option<f64>,
    /// Read a referral metric for a business instead of the caller: the referrals its team members made, past members included, for example biz_AbC123. Requires company:basic:read on that business and cannot be combined with user_id. Available on metrics that list referring_account_id.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub referring_account_id: Option<String>,
    /// Read a partner metric for a team lead and everyone under them in today's org chart, for example user_AbC123. Comma-separate up to 20 leads to read their teams together: a team inside another listed team counts once, and in an organization each team's earnings count at its own lead's share. Needs referring_account_id or a global query. As breakdown_by=team_lead_id, figures sit under the highest lead above the partner who earned them, so each group matches that lead's team_lead_id filter and the groups add up to the total. With team_lead_id set, or for a caller who reads only their own team, the groups are the leads under that person, who keeps the rest. Anyone with no lead is in a null group. Available on metrics that list team_lead_id.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub team_lead_id: Option<String>,
    /// On partner_reps, all counts the period's roster, earning counts those who earned in the period, and not_earning counts the roster minus them. On the other partner metrics, earning keeps the figures of the people partner_reps counts as earning over the whole range and not_earning keeps the figures of everyone else; those need referring_account_id or a global query. Defaults to all. Available on metrics that list activity.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub activity: Option<RetrieveTimeSeriesRequestActivity>,
    /// User ID of one partner, prefixed `user_`. The metric keeps only the figures credited to that partner. On payout metrics, it also keeps the payouts of deals they were added to. Use it with `referring_account_id` on metrics that list both. Available on metrics that list `earning_partner_id`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub earning_partner_id: Option<String>,
    /// Start of a range for the first paid sale of a referred business, as an ISO 8601 timestamp, for example `2026-01-01T00:00:00Z`. The metric keeps only the figures of referred businesses whose first paid sale is after this time. A paid sale counts only when its amount is above zero. Available on metrics that list `first_sale_after`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub first_sale_after: Option<String>,
    /// End of a range for the first paid sale of a referred business, as an ISO 8601 timestamp, for example `2026-02-01T00:00:00Z`. The metric keeps only the figures of referred businesses whose first paid sale is before this time. Available on metrics that list `first_sale_before`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub first_sale_before: Option<String>,
    /// Comma-separated list of income sources to keep, for example `sales,ad_spend`. The metric counts only payouts from the listed sources. Available on metrics that list `income_source`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub income_source: Option<String>,
    /// With a single breakdown_by, keep this many groups with the highest whole-range values. Every other group folds into one entry named other. A rate or an average ranks its groups by the deals it divides by. The other entry is measured from the underlying rows, so a distinct count or a rate stays exact rather than being added up from groups.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub breakdown_limit: Option<i64>,
    /// Whose figures the metric reads, one of the modes the metric lists. `global` reads all of Whop and takes no account_id. `public` reads the figures of Whop that are shown in public, and takes no account_id. Without it, the metric reads the account or user named.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub mode: Option<RetrieveTimeSeriesRequestMode>,
    /// Business ids (biz_...) to scope the series to. The series sums their figures. On a metric that lists account as a breakdown, it replaces account_id and takes at most 50 ids. On such a metric, breakdown_by=account returns an entry for each id. Available on metrics that list account_ids. With a mode other than `owner`, `global` and `public`, it is used with account_id. It keeps only these accounts inside the mode. An account that is not inside the mode adds nothing. It cannot be combined with `global` or `public`.
    #[serde(default)]
    pub account_ids: Vec<Option<String>>,
    /// Runner user ids (user_...) to scope the series to; the series sums the figures of the campaigns they hold. Available on metrics that list runner_ids.
    #[serde(default)]
    pub runner_ids: Vec<Option<String>>,
}

impl StatsTimeSeriesRetrieveQueryRequest {
    pub fn builder() -> StatsTimeSeriesRetrieveQueryRequestBuilder {
        <StatsTimeSeriesRetrieveQueryRequestBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct StatsTimeSeriesRetrieveQueryRequestBuilder {
    account_id: Option<String>,
    user_id: Option<String>,
    from: Option<String>,
    to: Option<String>,
    interval: Option<RetrieveTimeSeriesRequestInterval>,
    breakdown_by: Option<String>,
    convert_to: Option<String>,
    currency: Option<String>,
    time_zone: Option<String>,
    payment_method: Option<String>,
    card_network: Option<String>,
    dispute_reason: Option<String>,
    source: Option<String>,
    hostname: Option<String>,
    page: Option<String>,
    device_type: Option<String>,
    country_code: Option<String>,
    event_name: Option<String>,
    event_type: Option<RetrieveTimeSeriesRequestEventType>,
    custom_name: Option<String>,
    segment: Option<String>,
    category: Option<String>,
    merchant: Option<String>,
    fee_type: Option<String>,
    product: Option<String>,
    status: Option<String>,
    access_level: Option<String>,
    most_recent_action: Option<String>,
    referred_user_id: Option<String>,
    ad_campaign_ids: Option<Vec<Option<String>>>,
    ad_group_ids: Option<Vec<Option<String>>>,
    ad_ids: Option<Vec<Option<String>>>,
    snapshot_window: Option<RetrieveTimeSeriesRequestSnapshotWindow>,
    event: Option<String>,
    business_type: Option<String>,
    industry_type: Option<String>,
    product_category: Option<String>,
    account_country: Option<String>,
    issuer: Option<String>,
    webhook_id: Option<String>,
    conversion_window: Option<String>,
    mature_only: Option<bool>,
    steps: Option<RetrieveTimeSeriesRequestSteps>,
    compare_to: Option<String>,
    confidence_level: Option<f64>,
    contactable: Option<bool>,
    has_purchased: Option<bool>,
    first_seen_after: Option<DateTime<FixedOffset>>,
    first_seen_before: Option<DateTime<FixedOffset>>,
    last_seen_after: Option<DateTime<FixedOffset>>,
    last_seen_before: Option<DateTime<FixedOffset>>,
    first_seen_within_days: Option<i64>,
    last_seen_within_days: Option<i64>,
    known: Option<bool>,
    has_email: Option<bool>,
    has_phone: Option<bool>,
    ltv_gt: Option<f64>,
    ltv_gte: Option<f64>,
    ltv_lt: Option<f64>,
    ltv_lte: Option<f64>,
    aov_gt: Option<f64>,
    aov_gte: Option<f64>,
    aov_lt: Option<f64>,
    aov_lte: Option<f64>,
    purchase_count_gt: Option<f64>,
    purchase_count_gte: Option<f64>,
    purchase_count_lt: Option<f64>,
    purchase_count_lte: Option<f64>,
    event_count_gt: Option<f64>,
    event_count_gte: Option<f64>,
    event_count_lt: Option<f64>,
    event_count_lte: Option<f64>,
    referring_account_id: Option<String>,
    team_lead_id: Option<String>,
    activity: Option<RetrieveTimeSeriesRequestActivity>,
    earning_partner_id: Option<String>,
    first_sale_after: Option<String>,
    first_sale_before: Option<String>,
    income_source: Option<String>,
    breakdown_limit: Option<i64>,
    mode: Option<RetrieveTimeSeriesRequestMode>,
    account_ids: Option<Vec<Option<String>>>,
    runner_ids: Option<Vec<Option<String>>>,
}

impl StatsTimeSeriesRetrieveQueryRequestBuilder {
    pub fn account_id(mut self, value: impl Into<String>) -> Self {
        self.account_id = Some(value.into());
        self
    }

    pub fn user_id(mut self, value: impl Into<String>) -> Self {
        self.user_id = Some(value.into());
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

    pub fn interval(mut self, value: RetrieveTimeSeriesRequestInterval) -> Self {
        self.interval = Some(value);
        self
    }

    pub fn breakdown_by(mut self, value: impl Into<String>) -> Self {
        self.breakdown_by = Some(value.into());
        self
    }

    pub fn convert_to(mut self, value: impl Into<String>) -> Self {
        self.convert_to = Some(value.into());
        self
    }

    pub fn currency(mut self, value: impl Into<String>) -> Self {
        self.currency = Some(value.into());
        self
    }

    pub fn time_zone(mut self, value: impl Into<String>) -> Self {
        self.time_zone = Some(value.into());
        self
    }

    pub fn payment_method(mut self, value: impl Into<String>) -> Self {
        self.payment_method = Some(value.into());
        self
    }

    pub fn card_network(mut self, value: impl Into<String>) -> Self {
        self.card_network = Some(value.into());
        self
    }

    pub fn dispute_reason(mut self, value: impl Into<String>) -> Self {
        self.dispute_reason = Some(value.into());
        self
    }

    pub fn source(mut self, value: impl Into<String>) -> Self {
        self.source = Some(value.into());
        self
    }

    pub fn hostname(mut self, value: impl Into<String>) -> Self {
        self.hostname = Some(value.into());
        self
    }

    pub fn page(mut self, value: impl Into<String>) -> Self {
        self.page = Some(value.into());
        self
    }

    pub fn device_type(mut self, value: impl Into<String>) -> Self {
        self.device_type = Some(value.into());
        self
    }

    pub fn country_code(mut self, value: impl Into<String>) -> Self {
        self.country_code = Some(value.into());
        self
    }

    pub fn event_name(mut self, value: impl Into<String>) -> Self {
        self.event_name = Some(value.into());
        self
    }

    pub fn event_type(mut self, value: RetrieveTimeSeriesRequestEventType) -> Self {
        self.event_type = Some(value);
        self
    }

    pub fn custom_name(mut self, value: impl Into<String>) -> Self {
        self.custom_name = Some(value.into());
        self
    }

    pub fn segment(mut self, value: impl Into<String>) -> Self {
        self.segment = Some(value.into());
        self
    }

    pub fn category(mut self, value: impl Into<String>) -> Self {
        self.category = Some(value.into());
        self
    }

    pub fn merchant(mut self, value: impl Into<String>) -> Self {
        self.merchant = Some(value.into());
        self
    }

    pub fn fee_type(mut self, value: impl Into<String>) -> Self {
        self.fee_type = Some(value.into());
        self
    }

    pub fn product(mut self, value: impl Into<String>) -> Self {
        self.product = Some(value.into());
        self
    }

    pub fn status(mut self, value: impl Into<String>) -> Self {
        self.status = Some(value.into());
        self
    }

    pub fn access_level(mut self, value: impl Into<String>) -> Self {
        self.access_level = Some(value.into());
        self
    }

    pub fn most_recent_action(mut self, value: impl Into<String>) -> Self {
        self.most_recent_action = Some(value.into());
        self
    }

    pub fn referred_user_id(mut self, value: impl Into<String>) -> Self {
        self.referred_user_id = Some(value.into());
        self
    }

    pub fn ad_campaign_ids(mut self, value: Vec<Option<String>>) -> Self {
        self.ad_campaign_ids = Some(value);
        self
    }

    pub fn ad_group_ids(mut self, value: Vec<Option<String>>) -> Self {
        self.ad_group_ids = Some(value);
        self
    }

    pub fn ad_ids(mut self, value: Vec<Option<String>>) -> Self {
        self.ad_ids = Some(value);
        self
    }

    pub fn snapshot_window(mut self, value: RetrieveTimeSeriesRequestSnapshotWindow) -> Self {
        self.snapshot_window = Some(value);
        self
    }

    pub fn event(mut self, value: impl Into<String>) -> Self {
        self.event = Some(value.into());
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

    pub fn issuer(mut self, value: impl Into<String>) -> Self {
        self.issuer = Some(value.into());
        self
    }

    pub fn webhook_id(mut self, value: impl Into<String>) -> Self {
        self.webhook_id = Some(value.into());
        self
    }

    pub fn conversion_window(mut self, value: impl Into<String>) -> Self {
        self.conversion_window = Some(value.into());
        self
    }

    pub fn mature_only(mut self, value: bool) -> Self {
        self.mature_only = Some(value);
        self
    }

    pub fn steps(mut self, value: RetrieveTimeSeriesRequestSteps) -> Self {
        self.steps = Some(value);
        self
    }

    pub fn compare_to(mut self, value: impl Into<String>) -> Self {
        self.compare_to = Some(value.into());
        self
    }

    pub fn confidence_level(mut self, value: f64) -> Self {
        self.confidence_level = Some(value);
        self
    }

    pub fn contactable(mut self, value: bool) -> Self {
        self.contactable = Some(value);
        self
    }

    pub fn has_purchased(mut self, value: bool) -> Self {
        self.has_purchased = Some(value);
        self
    }

    pub fn first_seen_after(mut self, value: DateTime<FixedOffset>) -> Self {
        self.first_seen_after = Some(value);
        self
    }

    pub fn first_seen_before(mut self, value: DateTime<FixedOffset>) -> Self {
        self.first_seen_before = Some(value);
        self
    }

    pub fn last_seen_after(mut self, value: DateTime<FixedOffset>) -> Self {
        self.last_seen_after = Some(value);
        self
    }

    pub fn last_seen_before(mut self, value: DateTime<FixedOffset>) -> Self {
        self.last_seen_before = Some(value);
        self
    }

    pub fn first_seen_within_days(mut self, value: i64) -> Self {
        self.first_seen_within_days = Some(value);
        self
    }

    pub fn last_seen_within_days(mut self, value: i64) -> Self {
        self.last_seen_within_days = Some(value);
        self
    }

    pub fn known(mut self, value: bool) -> Self {
        self.known = Some(value);
        self
    }

    pub fn has_email(mut self, value: bool) -> Self {
        self.has_email = Some(value);
        self
    }

    pub fn has_phone(mut self, value: bool) -> Self {
        self.has_phone = Some(value);
        self
    }

    pub fn ltv_gt(mut self, value: f64) -> Self {
        self.ltv_gt = Some(value);
        self
    }

    pub fn ltv_gte(mut self, value: f64) -> Self {
        self.ltv_gte = Some(value);
        self
    }

    pub fn ltv_lt(mut self, value: f64) -> Self {
        self.ltv_lt = Some(value);
        self
    }

    pub fn ltv_lte(mut self, value: f64) -> Self {
        self.ltv_lte = Some(value);
        self
    }

    pub fn aov_gt(mut self, value: f64) -> Self {
        self.aov_gt = Some(value);
        self
    }

    pub fn aov_gte(mut self, value: f64) -> Self {
        self.aov_gte = Some(value);
        self
    }

    pub fn aov_lt(mut self, value: f64) -> Self {
        self.aov_lt = Some(value);
        self
    }

    pub fn aov_lte(mut self, value: f64) -> Self {
        self.aov_lte = Some(value);
        self
    }

    pub fn purchase_count_gt(mut self, value: f64) -> Self {
        self.purchase_count_gt = Some(value);
        self
    }

    pub fn purchase_count_gte(mut self, value: f64) -> Self {
        self.purchase_count_gte = Some(value);
        self
    }

    pub fn purchase_count_lt(mut self, value: f64) -> Self {
        self.purchase_count_lt = Some(value);
        self
    }

    pub fn purchase_count_lte(mut self, value: f64) -> Self {
        self.purchase_count_lte = Some(value);
        self
    }

    pub fn event_count_gt(mut self, value: f64) -> Self {
        self.event_count_gt = Some(value);
        self
    }

    pub fn event_count_gte(mut self, value: f64) -> Self {
        self.event_count_gte = Some(value);
        self
    }

    pub fn event_count_lt(mut self, value: f64) -> Self {
        self.event_count_lt = Some(value);
        self
    }

    pub fn event_count_lte(mut self, value: f64) -> Self {
        self.event_count_lte = Some(value);
        self
    }

    pub fn referring_account_id(mut self, value: impl Into<String>) -> Self {
        self.referring_account_id = Some(value.into());
        self
    }

    pub fn team_lead_id(mut self, value: impl Into<String>) -> Self {
        self.team_lead_id = Some(value.into());
        self
    }

    pub fn activity(mut self, value: RetrieveTimeSeriesRequestActivity) -> Self {
        self.activity = Some(value);
        self
    }

    pub fn earning_partner_id(mut self, value: impl Into<String>) -> Self {
        self.earning_partner_id = Some(value.into());
        self
    }

    pub fn first_sale_after(mut self, value: impl Into<String>) -> Self {
        self.first_sale_after = Some(value.into());
        self
    }

    pub fn first_sale_before(mut self, value: impl Into<String>) -> Self {
        self.first_sale_before = Some(value.into());
        self
    }

    pub fn income_source(mut self, value: impl Into<String>) -> Self {
        self.income_source = Some(value.into());
        self
    }

    pub fn breakdown_limit(mut self, value: i64) -> Self {
        self.breakdown_limit = Some(value);
        self
    }

    pub fn mode(mut self, value: RetrieveTimeSeriesRequestMode) -> Self {
        self.mode = Some(value);
        self
    }

    pub fn account_ids(mut self, value: Vec<Option<String>>) -> Self {
        self.account_ids = Some(value);
        self
    }

    pub fn runner_ids(mut self, value: Vec<Option<String>>) -> Self {
        self.runner_ids = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`StatsTimeSeriesRetrieveQueryRequest`].
    /// This method will fail if any of the following fields are not set:
    /// - [`from`](StatsTimeSeriesRetrieveQueryRequestBuilder::from)
    /// - [`to`](StatsTimeSeriesRetrieveQueryRequestBuilder::to)
    /// - [`ad_campaign_ids`](StatsTimeSeriesRetrieveQueryRequestBuilder::ad_campaign_ids)
    /// - [`ad_group_ids`](StatsTimeSeriesRetrieveQueryRequestBuilder::ad_group_ids)
    /// - [`ad_ids`](StatsTimeSeriesRetrieveQueryRequestBuilder::ad_ids)
    /// - [`account_ids`](StatsTimeSeriesRetrieveQueryRequestBuilder::account_ids)
    /// - [`runner_ids`](StatsTimeSeriesRetrieveQueryRequestBuilder::runner_ids)
    pub fn build(self) -> Result<StatsTimeSeriesRetrieveQueryRequest, BuildError> {
        Ok(StatsTimeSeriesRetrieveQueryRequest {
            account_id: self.account_id,
            user_id: self.user_id,
            from: self.from.ok_or_else(|| BuildError::missing_field("from"))?,
            to: self.to.ok_or_else(|| BuildError::missing_field("to"))?,
            interval: self.interval,
            breakdown_by: self.breakdown_by,
            convert_to: self.convert_to,
            currency: self.currency,
            time_zone: self.time_zone,
            payment_method: self.payment_method,
            card_network: self.card_network,
            dispute_reason: self.dispute_reason,
            source: self.source,
            hostname: self.hostname,
            page: self.page,
            device_type: self.device_type,
            country_code: self.country_code,
            event_name: self.event_name,
            event_type: self.event_type,
            custom_name: self.custom_name,
            segment: self.segment,
            category: self.category,
            merchant: self.merchant,
            fee_type: self.fee_type,
            product: self.product,
            status: self.status,
            access_level: self.access_level,
            most_recent_action: self.most_recent_action,
            referred_user_id: self.referred_user_id,
            ad_campaign_ids: self
                .ad_campaign_ids
                .ok_or_else(|| BuildError::missing_field("ad_campaign_ids"))?,
            ad_group_ids: self
                .ad_group_ids
                .ok_or_else(|| BuildError::missing_field("ad_group_ids"))?,
            ad_ids: self
                .ad_ids
                .ok_or_else(|| BuildError::missing_field("ad_ids"))?,
            snapshot_window: self.snapshot_window,
            event: self.event,
            business_type: self.business_type,
            industry_type: self.industry_type,
            product_category: self.product_category,
            account_country: self.account_country,
            issuer: self.issuer,
            webhook_id: self.webhook_id,
            conversion_window: self.conversion_window,
            mature_only: self.mature_only,
            steps: self.steps,
            compare_to: self.compare_to,
            confidence_level: self.confidence_level,
            contactable: self.contactable,
            has_purchased: self.has_purchased,
            first_seen_after: self.first_seen_after,
            first_seen_before: self.first_seen_before,
            last_seen_after: self.last_seen_after,
            last_seen_before: self.last_seen_before,
            first_seen_within_days: self.first_seen_within_days,
            last_seen_within_days: self.last_seen_within_days,
            known: self.known,
            has_email: self.has_email,
            has_phone: self.has_phone,
            ltv_gt: self.ltv_gt,
            ltv_gte: self.ltv_gte,
            ltv_lt: self.ltv_lt,
            ltv_lte: self.ltv_lte,
            aov_gt: self.aov_gt,
            aov_gte: self.aov_gte,
            aov_lt: self.aov_lt,
            aov_lte: self.aov_lte,
            purchase_count_gt: self.purchase_count_gt,
            purchase_count_gte: self.purchase_count_gte,
            purchase_count_lt: self.purchase_count_lt,
            purchase_count_lte: self.purchase_count_lte,
            event_count_gt: self.event_count_gt,
            event_count_gte: self.event_count_gte,
            event_count_lt: self.event_count_lt,
            event_count_lte: self.event_count_lte,
            referring_account_id: self.referring_account_id,
            team_lead_id: self.team_lead_id,
            activity: self.activity,
            earning_partner_id: self.earning_partner_id,
            first_sale_after: self.first_sale_after,
            first_sale_before: self.first_sale_before,
            income_source: self.income_source,
            breakdown_limit: self.breakdown_limit,
            mode: self.mode,
            account_ids: self
                .account_ids
                .ok_or_else(|| BuildError::missing_field("account_ids"))?,
            runner_ids: self
                .runner_ids
                .ok_or_else(|| BuildError::missing_field("runner_ids"))?,
        })
    }
}
