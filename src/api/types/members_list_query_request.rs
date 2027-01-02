pub use crate::prelude::*;

/// Query parameters for list
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct MembersListQueryRequest {
    /// The account to list members for (`biz_` tag). Defaults to the account the credential acts as.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub account_id: Option<String>,
    /// Filter by what the member can reach on the account.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub access_level: Option<ListMembersRequestAccessLevel>,
    /// Filter by whether the member is still part of the account.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub status: Option<ListMembersRequestStatus>,
    /// Only return members whose users match these `user_` identifiers.
    #[serde(default)]
    pub user_ids: Vec<Option<String>>,
    /// Match any of these ISO 3166-1 alpha-2 country codes. For example, `countries=CR&countries=MX` matches Costa Rica or Mexico.
    #[serde(default)]
    pub countries: Vec<Option<String>>,
    /// Match any of these state or region codes. Use `countries` to narrow the match.
    #[serde(default)]
    pub states: Vec<Option<String>>,
    /// Match any of these full city names. Repeat `cities` for multiple names. Commas are part of the name. Use `countries` and `states` to distinguish cities with the same name.
    #[serde(default)]
    pub cities: Vec<Option<String>>,
    /// Match the user's stored IANA time zone, such as `America/Costa_Rica`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub time_zone: Option<String>,
    /// Match the user's saved Whop language code, such as `es` for Spanish.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub locale: Option<String>,
    /// Exact USD total spent on this account, with up to two decimal places. Use `0` for zero spend. Omit both spending bounds.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers::option")]
    pub usd_total_spent: Option<f64>,
    /// Minimum USD total spent on this account, inclusive, with up to two decimal places. Omit `usd_total_spent`.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers::option")]
    pub usd_total_spent_min: Option<f64>,
    /// Maximum USD total spent on this account, inclusive, with up to two decimal places. Omit `usd_total_spent`.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers::option")]
    pub usd_total_spent_max: Option<f64>,
    /// Only return members whose `most_recent_action` is one of these values.
    #[serde(default)]
    pub most_recent_actions: Vec<Option<ListMembersRequestMostRecentActionsItem>>,
    /// Only return members with at least one invoice in one of these statuses. A quote is a `draft` invoice. An overdue invoice is `open`. Legacy invoices do not count. A search that takes over 5 seconds returns a 400. Requires `payment:basic:read`.
    #[serde(default)]
    pub invoice_statuses: Vec<Option<ListMembersRequestInvoiceStatusesItem>>,
    /// `active` returns members holding at least one membership that currently grants access; `inactive` returns members holding at least one membership that does not. Combined with `product_ids`, `variant_ids`, or `promo_code_ids`, one membership must match all of them.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub membership_status: Option<ListMembersRequestMembershipStatus>,
    /// Only return members holding a membership to one of these products, prefixed `prod_`. Unknown IDs match nothing.
    #[serde(default)]
    pub product_ids: Vec<Option<String>>,
    /// Only return members holding a membership on one of these variants, prefixed `plan_`. Unknown IDs match nothing.
    #[serde(default)]
    pub variant_ids: Vec<Option<String>>,
    /// Only return members holding a membership bought with one of these promo codes, prefixed `promo_`. Unknown IDs match nothing.
    #[serde(default)]
    pub promo_code_ids: Vec<Option<String>>,
    /// Only return members this affiliate referred, prefixed `aff_`. Requires `affiliate:basic:read` and sorts by `created_at` only. Unknown IDs match nothing.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub affiliate_id: Option<String>,
    /// Only return members bought by these accounts, prefixed `biz_`. Unknown IDs match nothing.
    #[serde(default)]
    pub buyer_account_ids: Vec<Option<String>>,
    /// JSON-encoded object of key and value pairs. Only returns members whose own metadata holds every pair with exactly that value, for example `{"utm_source":"twitter"}`. Takes up to 5 keys. Only the account's newest 50,000 members are searched, and a search that takes over 5 seconds returns a 400. Stored numbers and true or false values match their text. Nested query keys such as `metadata[utm_source]=twitter` also work.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub metadata: Option<String>,
    /// Only return customers whose support chat with the account is in this state. `needs_reply` means the customer wrote last and the chat is unresolved. `responded` means the team wrote last and the chat is unresolved. `resolved` means the chat was resolved. Combines with the other filters. Requires `support_chat:read`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub support_status: Option<ListMembersRequestSupportStatus>,
    /// `true` returns only members banned from the whole account. `false` returns only members without such a ban. A ban from one product does not count.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub banned: Option<bool>,
    /// Search members by name or username. An exact email address also matches when the credential holds the member:email:read scope. A phone number that matches returns only those members when the credential holds the member:phone:read scope. Numbers collected at checkout or imported into member metadata are searched on the account's newest 50,000 members. A phone search that takes over 5 seconds returns a 400, and more than 120 phone searches a minute return a 429.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub query: Option<String>,
    /// Only members who joined after this ISO 8601 timestamp.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub created_after: Option<String>,
    /// Only members who joined before this ISO 8601 timestamp.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub created_before: Option<String>,
    /// Sort field. `most_recent_action_at` and `last_activity_at` place members without one first when ascending and last when descending. `needs_reply` lists customers awaiting a support reply first, ordered by their latest qualifying message. Other members follow in last-activity order. Direction applies within each group. Requires `support_chat:read`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub order: Option<ListMembersRequestOrder>,
    /// Sort direction.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub direction: Option<ListMembersRequestDirection>,
    /// Number of results to return from the start of the range.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub first: Option<i64>,
    /// Return results after this cursor. Use `page_info.end_cursor` from the previous response to fetch the next page.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub after: Option<String>,
    /// Number of results to return from the end of the range.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub last: Option<i64>,
    /// Return results before this cursor. Use `page_info.start_cursor` from the previous response to fetch the previous page.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub before: Option<String>,
    /// Set to `true` to return the number of matching results in `page_info.total_count`. Send `first=0` as well to return the count without any results.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub include_total_count: Option<bool>,
}

impl MembersListQueryRequest {
    pub fn builder() -> MembersListQueryRequestBuilder {
        <MembersListQueryRequestBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct MembersListQueryRequestBuilder {
    account_id: Option<String>,
    access_level: Option<ListMembersRequestAccessLevel>,
    status: Option<ListMembersRequestStatus>,
    user_ids: Option<Vec<Option<String>>>,
    countries: Option<Vec<Option<String>>>,
    states: Option<Vec<Option<String>>>,
    cities: Option<Vec<Option<String>>>,
    time_zone: Option<String>,
    locale: Option<String>,
    usd_total_spent: Option<f64>,
    usd_total_spent_min: Option<f64>,
    usd_total_spent_max: Option<f64>,
    most_recent_actions: Option<Vec<Option<ListMembersRequestMostRecentActionsItem>>>,
    invoice_statuses: Option<Vec<Option<ListMembersRequestInvoiceStatusesItem>>>,
    membership_status: Option<ListMembersRequestMembershipStatus>,
    product_ids: Option<Vec<Option<String>>>,
    variant_ids: Option<Vec<Option<String>>>,
    promo_code_ids: Option<Vec<Option<String>>>,
    affiliate_id: Option<String>,
    buyer_account_ids: Option<Vec<Option<String>>>,
    metadata: Option<String>,
    support_status: Option<ListMembersRequestSupportStatus>,
    banned: Option<bool>,
    query: Option<String>,
    created_after: Option<String>,
    created_before: Option<String>,
    order: Option<ListMembersRequestOrder>,
    direction: Option<ListMembersRequestDirection>,
    first: Option<i64>,
    after: Option<String>,
    last: Option<i64>,
    before: Option<String>,
    include_total_count: Option<bool>,
}

impl MembersListQueryRequestBuilder {
    pub fn account_id(mut self, value: impl Into<String>) -> Self {
        self.account_id = Some(value.into());
        self
    }

    pub fn access_level(mut self, value: ListMembersRequestAccessLevel) -> Self {
        self.access_level = Some(value);
        self
    }

    pub fn status(mut self, value: ListMembersRequestStatus) -> Self {
        self.status = Some(value);
        self
    }

    pub fn user_ids(mut self, value: Vec<Option<String>>) -> Self {
        self.user_ids = Some(value);
        self
    }

    pub fn countries(mut self, value: Vec<Option<String>>) -> Self {
        self.countries = Some(value);
        self
    }

    pub fn states(mut self, value: Vec<Option<String>>) -> Self {
        self.states = Some(value);
        self
    }

    pub fn cities(mut self, value: Vec<Option<String>>) -> Self {
        self.cities = Some(value);
        self
    }

    pub fn time_zone(mut self, value: impl Into<String>) -> Self {
        self.time_zone = Some(value.into());
        self
    }

    pub fn locale(mut self, value: impl Into<String>) -> Self {
        self.locale = Some(value.into());
        self
    }

    pub fn usd_total_spent(mut self, value: f64) -> Self {
        self.usd_total_spent = Some(value);
        self
    }

    pub fn usd_total_spent_min(mut self, value: f64) -> Self {
        self.usd_total_spent_min = Some(value);
        self
    }

    pub fn usd_total_spent_max(mut self, value: f64) -> Self {
        self.usd_total_spent_max = Some(value);
        self
    }

    pub fn most_recent_actions(
        mut self,
        value: Vec<Option<ListMembersRequestMostRecentActionsItem>>,
    ) -> Self {
        self.most_recent_actions = Some(value);
        self
    }

    pub fn invoice_statuses(
        mut self,
        value: Vec<Option<ListMembersRequestInvoiceStatusesItem>>,
    ) -> Self {
        self.invoice_statuses = Some(value);
        self
    }

    pub fn membership_status(mut self, value: ListMembersRequestMembershipStatus) -> Self {
        self.membership_status = Some(value);
        self
    }

    pub fn product_ids(mut self, value: Vec<Option<String>>) -> Self {
        self.product_ids = Some(value);
        self
    }

    pub fn variant_ids(mut self, value: Vec<Option<String>>) -> Self {
        self.variant_ids = Some(value);
        self
    }

    pub fn promo_code_ids(mut self, value: Vec<Option<String>>) -> Self {
        self.promo_code_ids = Some(value);
        self
    }

    pub fn affiliate_id(mut self, value: impl Into<String>) -> Self {
        self.affiliate_id = Some(value.into());
        self
    }

    pub fn buyer_account_ids(mut self, value: Vec<Option<String>>) -> Self {
        self.buyer_account_ids = Some(value);
        self
    }

    pub fn metadata(mut self, value: impl Into<String>) -> Self {
        self.metadata = Some(value.into());
        self
    }

    pub fn support_status(mut self, value: ListMembersRequestSupportStatus) -> Self {
        self.support_status = Some(value);
        self
    }

    pub fn banned(mut self, value: bool) -> Self {
        self.banned = Some(value);
        self
    }

    pub fn query(mut self, value: impl Into<String>) -> Self {
        self.query = Some(value.into());
        self
    }

    pub fn created_after(mut self, value: impl Into<String>) -> Self {
        self.created_after = Some(value.into());
        self
    }

    pub fn created_before(mut self, value: impl Into<String>) -> Self {
        self.created_before = Some(value.into());
        self
    }

    pub fn order(mut self, value: ListMembersRequestOrder) -> Self {
        self.order = Some(value);
        self
    }

    pub fn direction(mut self, value: ListMembersRequestDirection) -> Self {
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

    pub fn last(mut self, value: i64) -> Self {
        self.last = Some(value);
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

    /// Consumes the builder and constructs a [`MembersListQueryRequest`].
    /// This method will fail if any of the following fields are not set:
    /// - [`user_ids`](MembersListQueryRequestBuilder::user_ids)
    /// - [`countries`](MembersListQueryRequestBuilder::countries)
    /// - [`states`](MembersListQueryRequestBuilder::states)
    /// - [`cities`](MembersListQueryRequestBuilder::cities)
    /// - [`most_recent_actions`](MembersListQueryRequestBuilder::most_recent_actions)
    /// - [`invoice_statuses`](MembersListQueryRequestBuilder::invoice_statuses)
    /// - [`product_ids`](MembersListQueryRequestBuilder::product_ids)
    /// - [`variant_ids`](MembersListQueryRequestBuilder::variant_ids)
    /// - [`promo_code_ids`](MembersListQueryRequestBuilder::promo_code_ids)
    /// - [`buyer_account_ids`](MembersListQueryRequestBuilder::buyer_account_ids)
    pub fn build(self) -> Result<MembersListQueryRequest, BuildError> {
        Ok(MembersListQueryRequest {
            account_id: self.account_id,
            access_level: self.access_level,
            status: self.status,
            user_ids: self
                .user_ids
                .ok_or_else(|| BuildError::missing_field("user_ids"))?,
            countries: self
                .countries
                .ok_or_else(|| BuildError::missing_field("countries"))?,
            states: self
                .states
                .ok_or_else(|| BuildError::missing_field("states"))?,
            cities: self
                .cities
                .ok_or_else(|| BuildError::missing_field("cities"))?,
            time_zone: self.time_zone,
            locale: self.locale,
            usd_total_spent: self.usd_total_spent,
            usd_total_spent_min: self.usd_total_spent_min,
            usd_total_spent_max: self.usd_total_spent_max,
            most_recent_actions: self
                .most_recent_actions
                .ok_or_else(|| BuildError::missing_field("most_recent_actions"))?,
            invoice_statuses: self
                .invoice_statuses
                .ok_or_else(|| BuildError::missing_field("invoice_statuses"))?,
            membership_status: self.membership_status,
            product_ids: self
                .product_ids
                .ok_or_else(|| BuildError::missing_field("product_ids"))?,
            variant_ids: self
                .variant_ids
                .ok_or_else(|| BuildError::missing_field("variant_ids"))?,
            promo_code_ids: self
                .promo_code_ids
                .ok_or_else(|| BuildError::missing_field("promo_code_ids"))?,
            affiliate_id: self.affiliate_id,
            buyer_account_ids: self
                .buyer_account_ids
                .ok_or_else(|| BuildError::missing_field("buyer_account_ids"))?,
            metadata: self.metadata,
            support_status: self.support_status,
            banned: self.banned,
            query: self.query,
            created_after: self.created_after,
            created_before: self.created_before,
            order: self.order,
            direction: self.direction,
            first: self.first,
            after: self.after,
            last: self.last,
            before: self.before,
            include_total_count: self.include_total_count,
        })
    }
}
