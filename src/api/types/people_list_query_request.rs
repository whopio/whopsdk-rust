pub use crate::prelude::*;

/// Query parameters for list
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct PeopleListQueryRequest {
    /// Account ID, prefixed `biz_`. Optional for account API keys; required for credentials that can access multiple accounts.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub account_id: Option<String>,
    /// Search people by name, email, phone, or whop user ID (case-insensitive substring match).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub query: Option<String>,
    /// Only include people acquired from any of these sources — canonical paths (whop:<campaign>:<group>:<ad>, ext:<platform>:..., referrer:<domain>, direct, other), exact or with a trailing :* prefix. The same vocabulary the events / people metrics use.
    #[serde(default)]
    pub source: Vec<Option<String>>,
    /// Attribution model the source filter matches against (defaults to last_touch).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub attribution_model: Option<ListPeopleRequestAttributionModel>,
    /// Only include people who fired any of these events, e.g. payment.completed or page.checkout.view.
    #[serde(default)]
    pub event_name: Vec<Option<String>>,
    /// Only include people who fired this custom pixel event.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub custom_event: Option<String>,
    /// Match activity within a rolling number of days. Cannot be combined with event_from/event_to.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub event_within_days: Option<i64>,
    /// Inclusive activity-window start. Alias for event_from.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    #[serde(with = "crate::core::flexible_datetime::offset::option")]
    pub from: Option<DateTime<FixedOffset>>,
    /// Inclusive activity-window end. Alias for event_to.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    #[serde(with = "crate::core::flexible_datetime::offset::option")]
    pub to: Option<DateTime<FixedOffset>>,
    /// The inclusive start of the matching activity window.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    #[serde(with = "crate::core::flexible_datetime::offset::option")]
    pub event_from: Option<DateTime<FixedOffset>>,
    /// The inclusive end of the matching activity window, for both stats drilldowns and saved audiences.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    #[serde(with = "crate::core::flexible_datetime::offset::option")]
    pub event_to: Option<DateTime<FixedOffset>>,
    /// Only include people in this audience. An audience that keeps itself up to date resolves to the People filters that define it, so this always reflects who matches now; uploaded lists and point-in-time snapshots match their recorded members.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub audience_id: Option<String>,
    /// Only include the person linked to this whop user ID.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub user_id: Option<String>,
    /// Only include the person linked to this email address.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub email: Option<String>,
    /// Only include the person linked to this phone number.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub phone: Option<String>,
    /// Only include people with activity from this ISO 3166-1 alpha-2 country code.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub country: Option<String>,
    /// true for customers only, false for people who have never purchased.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub has_purchased: Option<bool>,
    /// true for people who have an email address or phone number — the ones an ad platform can match.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub contactable: Option<bool>,
    /// Only include people first seen within this many days, as a rolling window.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub first_seen_within_days: Option<i64>,
    /// Only include people last seen within this many days, as a rolling window.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub last_seen_within_days: Option<i64>,
    /// Only include people first seen at or after this ISO 8601 timestamp.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    #[serde(with = "crate::core::flexible_datetime::offset::option")]
    pub first_seen_after: Option<DateTime<FixedOffset>>,
    /// Only include people first seen before this ISO 8601 timestamp.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    #[serde(with = "crate::core::flexible_datetime::offset::option")]
    pub first_seen_before: Option<DateTime<FixedOffset>>,
    /// Only include people last seen at or after this ISO 8601 timestamp.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    #[serde(with = "crate::core::flexible_datetime::offset::option")]
    pub last_seen_after: Option<DateTime<FixedOffset>>,
    /// Only include people last seen before this ISO 8601 timestamp.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    #[serde(with = "crate::core::flexible_datetime::offset::option")]
    pub last_seen_before: Option<DateTime<FixedOffset>>,
    /// Select people whose lifetime ltv is greater than this value. LTV and AOV are in USD.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers::option")]
    pub ltv_gt: Option<f64>,
    /// Select people whose lifetime ltv is at least this value. LTV and AOV are in USD.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers::option")]
    pub ltv_gte: Option<f64>,
    /// Select people whose lifetime ltv is less than this value. LTV and AOV are in USD.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers::option")]
    pub ltv_lt: Option<f64>,
    /// Select people whose lifetime ltv is at most this value. LTV and AOV are in USD.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers::option")]
    pub ltv_lte: Option<f64>,
    /// Select people whose lifetime aov is greater than this value. LTV and AOV are in USD.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers::option")]
    pub aov_gt: Option<f64>,
    /// Select people whose lifetime aov is at least this value. LTV and AOV are in USD.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers::option")]
    pub aov_gte: Option<f64>,
    /// Select people whose lifetime aov is less than this value. LTV and AOV are in USD.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers::option")]
    pub aov_lt: Option<f64>,
    /// Select people whose lifetime aov is at most this value. LTV and AOV are in USD.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers::option")]
    pub aov_lte: Option<f64>,
    /// Select people whose lifetime purchase_count is greater than this value. LTV and AOV are in USD.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers::option")]
    pub purchase_count_gt: Option<f64>,
    /// Select people whose lifetime purchase_count is at least this value. LTV and AOV are in USD.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers::option")]
    pub purchase_count_gte: Option<f64>,
    /// Select people whose lifetime purchase_count is less than this value. LTV and AOV are in USD.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers::option")]
    pub purchase_count_lt: Option<f64>,
    /// Select people whose lifetime purchase_count is at most this value. LTV and AOV are in USD.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers::option")]
    pub purchase_count_lte: Option<f64>,
    /// Select people whose lifetime event_count is greater than this value. LTV and AOV are in USD.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers::option")]
    pub event_count_gt: Option<f64>,
    /// Select people whose lifetime event_count is at least this value. LTV and AOV are in USD.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers::option")]
    pub event_count_gte: Option<f64>,
    /// Select people whose lifetime event_count is less than this value. LTV and AOV are in USD.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers::option")]
    pub event_count_lt: Option<f64>,
    /// Select people whose lifetime event_count is at most this value. LTV and AOV are in USD.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers::option")]
    pub event_count_lte: Option<f64>,
    /// Number of results to return from the start of the range.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub first: Option<i64>,
    /// Return results after this cursor. Use `page_info.end_cursor` from the previous response to fetch the next page.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub after: Option<String>,
    /// Return results before this cursor. Use `page_info.start_cursor` from the previous response to fetch the previous page.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub before: Option<String>,
    /// Set to `true` to return the number of matching results in `page_info.total_count`. Send `first=0` as well to return the count without any results.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub include_total_count: Option<bool>,
    /// Column to sort by. Defaults to last_seen_at.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub order: Option<ListPeopleRequestOrder>,
    /// Sort direction. Defaults to desc.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub direction: Option<ListPeopleRequestDirection>,
}

impl PeopleListQueryRequest {
    pub fn builder() -> PeopleListQueryRequestBuilder {
        <PeopleListQueryRequestBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct PeopleListQueryRequestBuilder {
    account_id: Option<String>,
    query: Option<String>,
    source: Option<Vec<Option<String>>>,
    attribution_model: Option<ListPeopleRequestAttributionModel>,
    event_name: Option<Vec<Option<String>>>,
    custom_event: Option<String>,
    event_within_days: Option<i64>,
    from: Option<DateTime<FixedOffset>>,
    to: Option<DateTime<FixedOffset>>,
    event_from: Option<DateTime<FixedOffset>>,
    event_to: Option<DateTime<FixedOffset>>,
    audience_id: Option<String>,
    user_id: Option<String>,
    email: Option<String>,
    phone: Option<String>,
    country: Option<String>,
    has_purchased: Option<bool>,
    contactable: Option<bool>,
    first_seen_within_days: Option<i64>,
    last_seen_within_days: Option<i64>,
    first_seen_after: Option<DateTime<FixedOffset>>,
    first_seen_before: Option<DateTime<FixedOffset>>,
    last_seen_after: Option<DateTime<FixedOffset>>,
    last_seen_before: Option<DateTime<FixedOffset>>,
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
    first: Option<i64>,
    after: Option<String>,
    before: Option<String>,
    include_total_count: Option<bool>,
    order: Option<ListPeopleRequestOrder>,
    direction: Option<ListPeopleRequestDirection>,
}

impl PeopleListQueryRequestBuilder {
    pub fn account_id(mut self, value: impl Into<String>) -> Self {
        self.account_id = Some(value.into());
        self
    }

    pub fn query(mut self, value: impl Into<String>) -> Self {
        self.query = Some(value.into());
        self
    }

    pub fn source(mut self, value: Vec<Option<String>>) -> Self {
        self.source = Some(value);
        self
    }

    pub fn attribution_model(mut self, value: ListPeopleRequestAttributionModel) -> Self {
        self.attribution_model = Some(value);
        self
    }

    pub fn event_name(mut self, value: Vec<Option<String>>) -> Self {
        self.event_name = Some(value);
        self
    }

    pub fn custom_event(mut self, value: impl Into<String>) -> Self {
        self.custom_event = Some(value.into());
        self
    }

    pub fn event_within_days(mut self, value: i64) -> Self {
        self.event_within_days = Some(value);
        self
    }

    pub fn from(mut self, value: DateTime<FixedOffset>) -> Self {
        self.from = Some(value);
        self
    }

    pub fn to(mut self, value: DateTime<FixedOffset>) -> Self {
        self.to = Some(value);
        self
    }

    pub fn event_from(mut self, value: DateTime<FixedOffset>) -> Self {
        self.event_from = Some(value);
        self
    }

    pub fn event_to(mut self, value: DateTime<FixedOffset>) -> Self {
        self.event_to = Some(value);
        self
    }

    pub fn audience_id(mut self, value: impl Into<String>) -> Self {
        self.audience_id = Some(value.into());
        self
    }

    pub fn user_id(mut self, value: impl Into<String>) -> Self {
        self.user_id = Some(value.into());
        self
    }

    pub fn email(mut self, value: impl Into<String>) -> Self {
        self.email = Some(value.into());
        self
    }

    pub fn phone(mut self, value: impl Into<String>) -> Self {
        self.phone = Some(value.into());
        self
    }

    pub fn country(mut self, value: impl Into<String>) -> Self {
        self.country = Some(value.into());
        self
    }

    pub fn has_purchased(mut self, value: bool) -> Self {
        self.has_purchased = Some(value);
        self
    }

    pub fn contactable(mut self, value: bool) -> Self {
        self.contactable = Some(value);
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

    pub fn first(mut self, value: i64) -> Self {
        self.first = Some(value);
        self
    }

    pub fn after(mut self, value: impl Into<String>) -> Self {
        self.after = Some(value.into());
        self
    }

    pub fn before(mut self, value: impl Into<String>) -> Self {
        self.before = Some(value.into());
        self
    }

    pub fn include_total_count(mut self, value: bool) -> Self {
        self.include_total_count = Some(value);
        self
    }

    pub fn order(mut self, value: ListPeopleRequestOrder) -> Self {
        self.order = Some(value);
        self
    }

    pub fn direction(mut self, value: ListPeopleRequestDirection) -> Self {
        self.direction = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`PeopleListQueryRequest`].
    /// This method will fail if any of the following fields are not set:
    /// - [`source`](PeopleListQueryRequestBuilder::source)
    /// - [`event_name`](PeopleListQueryRequestBuilder::event_name)
    pub fn build(self) -> Result<PeopleListQueryRequest, BuildError> {
        Ok(PeopleListQueryRequest {
            account_id: self.account_id,
            query: self.query,
            source: self
                .source
                .ok_or_else(|| BuildError::missing_field("source"))?,
            attribution_model: self.attribution_model,
            event_name: self
                .event_name
                .ok_or_else(|| BuildError::missing_field("event_name"))?,
            custom_event: self.custom_event,
            event_within_days: self.event_within_days,
            from: self.from,
            to: self.to,
            event_from: self.event_from,
            event_to: self.event_to,
            audience_id: self.audience_id,
            user_id: self.user_id,
            email: self.email,
            phone: self.phone,
            country: self.country,
            has_purchased: self.has_purchased,
            contactable: self.contactable,
            first_seen_within_days: self.first_seen_within_days,
            last_seen_within_days: self.last_seen_within_days,
            first_seen_after: self.first_seen_after,
            first_seen_before: self.first_seen_before,
            last_seen_after: self.last_seen_after,
            last_seen_before: self.last_seen_before,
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
            first: self.first,
            after: self.after,
            before: self.before,
            include_total_count: self.include_total_count,
            order: self.order,
            direction: self.direction,
        })
    }
}
