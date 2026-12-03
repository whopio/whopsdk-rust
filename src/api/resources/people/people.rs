use crate::api::*;
use crate::{ApiError, ClientConfig, HttpClient, QueryBuilder, RequestOptions};
use crate::{AsyncPaginator, PaginationResult};
use reqwest::Method;

pub struct PeopleClient {
    pub http_client: HttpClient,
}

impl PeopleClient {
    pub fn new(config: ClientConfig) -> Result<Self, ApiError> {
        Ok(Self {
            http_client: HttpClient::new(config.clone())?,
        })
    }

    /// Lists the people (visitors and customers) of an account: identity-linked profiles assembled from every pixel, payment, and platform event. Filter and sort them to segment an account's audience.
    ///
    /// # Arguments
    ///
    /// * `account_id` - Account ID, prefixed `biz_`. Optional for account API keys; required for credentials that can access multiple accounts.
    /// * `query` - Search people by name, email, phone, or whop user ID (case-insensitive substring match).
    /// * `source` - Only include people acquired from any of these sources — canonical paths (whop:<campaign>:<group>:<ad>, ext:<platform>:..., referrer:<domain>, direct, other), exact or with a trailing :* prefix. The same vocabulary the events / people metrics use.
    /// * `attribution_model` - Attribution model the source filter matches against (defaults to last_touch).
    /// * `event_name` - Only include people who fired any of these events, e.g. payment.completed or page.checkout.view.
    /// * `custom_event` - Only include people who fired this custom pixel event.
    /// * `event_within_days` - Match activity within a rolling number of days. Cannot be combined with event_from/event_to.
    /// * `from` - Inclusive activity-window start. Alias for event_from.
    /// * `to` - Inclusive activity-window end. Alias for event_to.
    /// * `event_from` - The inclusive start of the matching activity window.
    /// * `event_to` - The inclusive end of the matching activity window, for both stats drilldowns and saved audiences.
    /// * `audience_id` - Only include people in this audience. An audience that keeps itself up to date resolves to the People filters that define it, so this always reflects who matches now; uploaded lists and point-in-time snapshots match their recorded members.
    /// * `user_id` - Only include the person linked to this whop user ID.
    /// * `email` - Only include the person linked to this email address.
    /// * `phone` - Only include the person linked to this phone number.
    /// * `country` - Only include people with activity from this ISO 3166-1 alpha-2 country code.
    /// * `has_purchased` - true for customers only, false for people who have never purchased.
    /// * `contactable` - true for people who have an email address or phone number — the ones an ad platform can match.
    /// * `first_seen_within_days` - Only include people first seen within this many days, as a rolling window.
    /// * `last_seen_within_days` - Only include people last seen within this many days, as a rolling window.
    /// * `first_seen_after` - Only include people first seen at or after this ISO 8601 timestamp.
    /// * `first_seen_before` - Only include people first seen before this ISO 8601 timestamp.
    /// * `last_seen_after` - Only include people last seen at or after this ISO 8601 timestamp.
    /// * `last_seen_before` - Only include people last seen before this ISO 8601 timestamp.
    /// * `ltv_gt` - Select people whose lifetime ltv is greater than this value. LTV and AOV are in USD.
    /// * `ltv_gte` - Select people whose lifetime ltv is at least this value. LTV and AOV are in USD.
    /// * `ltv_lt` - Select people whose lifetime ltv is less than this value. LTV and AOV are in USD.
    /// * `ltv_lte` - Select people whose lifetime ltv is at most this value. LTV and AOV are in USD.
    /// * `aov_gt` - Select people whose lifetime aov is greater than this value. LTV and AOV are in USD.
    /// * `aov_gte` - Select people whose lifetime aov is at least this value. LTV and AOV are in USD.
    /// * `aov_lt` - Select people whose lifetime aov is less than this value. LTV and AOV are in USD.
    /// * `aov_lte` - Select people whose lifetime aov is at most this value. LTV and AOV are in USD.
    /// * `purchase_count_gt` - Select people whose lifetime purchase_count is greater than this value. LTV and AOV are in USD.
    /// * `purchase_count_gte` - Select people whose lifetime purchase_count is at least this value. LTV and AOV are in USD.
    /// * `purchase_count_lt` - Select people whose lifetime purchase_count is less than this value. LTV and AOV are in USD.
    /// * `purchase_count_lte` - Select people whose lifetime purchase_count is at most this value. LTV and AOV are in USD.
    /// * `event_count_gt` - Select people whose lifetime event_count is greater than this value. LTV and AOV are in USD.
    /// * `event_count_gte` - Select people whose lifetime event_count is at least this value. LTV and AOV are in USD.
    /// * `event_count_lt` - Select people whose lifetime event_count is less than this value. LTV and AOV are in USD.
    /// * `event_count_lte` - Select people whose lifetime event_count is at most this value. LTV and AOV are in USD.
    /// * `first` - Number of results to return from the start of the range.
    /// * `after` - Return results after this cursor. Use `page_info.end_cursor` from the previous response to fetch the next page.
    /// * `before` - Return results before this cursor. Use `page_info.start_cursor` from the previous response to fetch the previous page.
    /// * `include_total_count` - Set to `true` to return the number of matching results in `page_info.total_count`. Send `first=0` as well to return the count without any results.
    /// * `order` - Column to sort by. Defaults to last_seen_at.
    /// * `direction` - Sort direction. Defaults to desc.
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
    ///         .people
    ///         .list(
    ///             &PeopleListQueryRequest {
    ///                 source: vec![Some("direct".to_string())],
    ///                 event_name: vec![Some("payment.completed".to_string())],
    ///                 account_id: None,
    ///                 query: None,
    ///                 attribution_model: None,
    ///                 custom_event: None,
    ///                 event_within_days: None,
    ///                 from: None,
    ///                 to: None,
    ///                 event_from: None,
    ///                 event_to: None,
    ///                 audience_id: None,
    ///                 user_id: None,
    ///                 email: None,
    ///                 phone: None,
    ///                 country: None,
    ///                 has_purchased: None,
    ///                 contactable: None,
    ///                 first_seen_within_days: None,
    ///                 last_seen_within_days: None,
    ///                 first_seen_after: None,
    ///                 first_seen_before: None,
    ///                 last_seen_after: None,
    ///                 last_seen_before: None,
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
    ///                 first: None,
    ///                 after: None,
    ///                 before: None,
    ///                 include_total_count: None,
    ///                 order: None,
    ///                 direction: None,
    ///             },
    ///             None,
    ///         )
    ///         .await;
    /// }
    /// ```
    pub async fn list(
        &self,
        request: &PeopleListQueryRequest,
        options: Option<RequestOptions>,
    ) -> Result<ListPeopleResponse, ApiError> {
        let options = {
            let mut o = options.unwrap_or_default();
            o.additional_headers
                .entry("Api-Version-Date".to_string())
                .or_insert_with(|| "2026-12-03-1".to_string());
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
                "people",
                None,
                QueryBuilder::new()
                    .string("account_id", request.account_id.clone())
                    .structured_query("query", request.query.clone())
                    .string_array("source", request.source.clone())
                    .serialize("attribution_model", request.attribution_model.clone())
                    .string_array("event_name", request.event_name.clone())
                    .string("custom_event", request.custom_event.clone())
                    .int("event_within_days", request.event_within_days.clone())
                    .datetime("from", request.from.clone())
                    .datetime("to", request.to.clone())
                    .datetime("event_from", request.event_from.clone())
                    .datetime("event_to", request.event_to.clone())
                    .string("audience_id", request.audience_id.clone())
                    .string("user_id", request.user_id.clone())
                    .string("email", request.email.clone())
                    .string("phone", request.phone.clone())
                    .string("country", request.country.clone())
                    .bool("has_purchased", request.has_purchased.clone())
                    .bool("contactable", request.contactable.clone())
                    .int(
                        "first_seen_within_days",
                        request.first_seen_within_days.clone(),
                    )
                    .int(
                        "last_seen_within_days",
                        request.last_seen_within_days.clone(),
                    )
                    .datetime("first_seen_after", request.first_seen_after.clone())
                    .datetime("first_seen_before", request.first_seen_before.clone())
                    .datetime("last_seen_after", request.last_seen_after.clone())
                    .datetime("last_seen_before", request.last_seen_before.clone())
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
                    .int("first", request.first.clone())
                    .string("after", request.after.clone())
                    .string("before", request.before.clone())
                    .bool("include_total_count", request.include_total_count.clone())
                    .serialize("order", request.order.clone())
                    .serialize("direction", request.direction.clone())
                    .build(),
                options,
            )
            .await
    }

    pub async fn list_paginated(
        &self,
        request: &PeopleListQueryRequest,
        options: Option<RequestOptions>,
    ) -> Result<AsyncPaginator<serde_json::Value>, ApiError> {
        let http_client = std::sync::Arc::new(self.http_client.clone());
        let base_query_params = QueryBuilder::new()
            .string("account_id", request.account_id.clone())
            .structured_query("query", request.query.clone())
            .string_array("source", request.source.clone())
            .serialize("attribution_model", request.attribution_model.clone())
            .string_array("event_name", request.event_name.clone())
            .string("custom_event", request.custom_event.clone())
            .int("event_within_days", request.event_within_days.clone())
            .datetime("from", request.from.clone())
            .datetime("to", request.to.clone())
            .datetime("event_from", request.event_from.clone())
            .datetime("event_to", request.event_to.clone())
            .string("audience_id", request.audience_id.clone())
            .string("user_id", request.user_id.clone())
            .string("email", request.email.clone())
            .string("phone", request.phone.clone())
            .string("country", request.country.clone())
            .bool("has_purchased", request.has_purchased.clone())
            .bool("contactable", request.contactable.clone())
            .int(
                "first_seen_within_days",
                request.first_seen_within_days.clone(),
            )
            .int(
                "last_seen_within_days",
                request.last_seen_within_days.clone(),
            )
            .datetime("first_seen_after", request.first_seen_after.clone())
            .datetime("first_seen_before", request.first_seen_before.clone())
            .datetime("last_seen_after", request.last_seen_after.clone())
            .datetime("last_seen_before", request.last_seen_before.clone())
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
            .int("first", request.first.clone())
            .string("before", request.before.clone())
            .bool("include_total_count", request.include_total_count.clone())
            .serialize("order", request.order.clone())
            .serialize("direction", request.direction.clone())
            .build();
        let options_clone = options.clone();

        AsyncPaginator::new(
            http_client,
            move |client, cursor_value| {
                let mut query_params: Vec<(String, String)> =
                    base_query_params.clone().unwrap_or_default();
                if let Some(cursor) = cursor_value {
                    // Add cursor parameter based on pagination configuration
                    query_params.push(("after".to_string(), cursor));
                }
                let options_for_request = options_clone.clone();

                // Clone captured variables to move into the async block

                Box::pin(async move {
                    let raw_response = client
                        .execute_request_raw::<serde_json::Value>(
                            Method::GET,
                            "people",
                            None,
                            Some(query_params),
                            options_for_request,
                        )
                        .await?;
                    let response = raw_response.body;

                    // Extract pagination info from response
                    // Generic field extraction using pagination configuration
                    let items: Vec<serde_json::Value> = response
                        .get("data")
                        .and_then(|v| v.as_array())
                        .map(|arr| arr.clone())
                        .unwrap_or_default();

                    let next_cursor: Option<String> = response
                        .get("page_info")
                        .and_then(|v| v.get("end_cursor"))
                        .and_then(|v| v.as_str().map(|s| s.to_string()));
                    let has_next_page = next_cursor.is_some();

                    Ok(PaginationResult {
                        items,
                        next_cursor,
                        has_next_page,
                        response: Some(response),
                        status_code: raw_response.status_code,
                        headers: raw_response.headers,
                    })
                })
            },
            None, // Start with no cursor
        )
    }

    /// Retrieves one person for an account, looked up by person ID, user ID, email address, or phone number.
    ///
    /// # Arguments
    ///
    /// * `id` - The person ID (prefixed `prsn_`), user ID (prefixed `user_`), email address, or phone number to look up. A merged person resolves to the surviving profile.
    /// * `account_id` - Account ID, prefixed `biz_`. Optional for account API keys; required for credentials that can access multiple accounts.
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
    ///         .people
    ///         .retrieve(
    ///             &"id".to_string(),
    ///             &PeopleRetrieveQueryRequest {
    ///                 ..Default::default()
    ///             },
    ///             None,
    ///         )
    ///         .await;
    /// }
    /// ```
    pub async fn retrieve(
        &self,
        id: &str,
        request: &PeopleRetrieveQueryRequest,
        options: Option<RequestOptions>,
    ) -> Result<RetrievePeopleResponse, ApiError> {
        let options = {
            let mut o = options.unwrap_or_default();
            o.additional_headers
                .entry("Api-Version-Date".to_string())
                .or_insert_with(|| "2026-12-03-1".to_string());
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
                &format!("people/{}", id),
                None,
                QueryBuilder::new()
                    .string("account_id", request.account_id.clone())
                    .build(),
                options,
            )
            .await
    }
}
