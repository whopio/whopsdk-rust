use crate::api::*;
use crate::{ApiError, ClientConfig, HttpClient, QueryBuilder, RequestOptions};
use crate::{AsyncPaginator, PaginationResult};
use reqwest::Method;

pub mod logs;
pub use logs::LogsClient;
pub mod notes;
pub use notes::NotesClient;
pub struct MembersClient {
    pub http_client: HttpClient,
    pub logs: LogsClient,
    pub notes: NotesClient,
}

impl MembersClient {
    pub fn new(config: ClientConfig) -> Result<Self, ApiError> {
        Ok(Self {
            http_client: HttpClient::new(config.clone())?,
            logs: LogsClient::new(config.clone())?,
            notes: NotesClient::new(config.clone())?,
        })
    }

    /// Lists the members of an account, including those who have never made a purchase. Members must match every supplied filter. Within each location filter, any listed value matches. Users with missing profile values do not match filters on those values. Location and time zone filters exclude users who hide their location. Profile and spending filters search only the account's newest 90,000 member records, including drafts, before filtering and sorting. With metadata, the smaller metadata limit applies. These searches return a 400 error if they take over 5 seconds.
    ///
    /// # Arguments
    ///
    /// * `account_id` - The account to list members for (`biz_` tag). Defaults to the account the credential acts as.
    /// * `access_level` - Filter by what the member can reach on the account.
    /// * `status` - Filter by whether the member is still part of the account.
    /// * `user_ids` - Only return members whose users match these `user_` identifiers.
    /// * `countries` - Match any of these ISO 3166-1 alpha-2 country codes. For example, `countries=CR&countries=MX` matches Costa Rica or Mexico.
    /// * `states` - Match any of these state or region codes. Use `countries` to narrow the match.
    /// * `cities` - Match any of these full city names. Repeat `cities` for multiple names. Commas are part of the name. Use `countries` and `states` to distinguish cities with the same name.
    /// * `time_zone` - Match the user's stored IANA time zone, such as `America/Costa_Rica`.
    /// * `locale` - Match the user's saved Whop language code, such as `es` for Spanish.
    /// * `usd_total_spent` - Exact USD total spent on this account, with up to two decimal places. Use `0` for zero spend. Omit both spending bounds.
    /// * `usd_total_spent_min` - Minimum USD total spent on this account, inclusive, with up to two decimal places. Omit `usd_total_spent`.
    /// * `usd_total_spent_max` - Maximum USD total spent on this account, inclusive, with up to two decimal places. Omit `usd_total_spent`.
    /// * `most_recent_actions` - Only return members whose `most_recent_action` is one of these values.
    /// * `invoice_statuses` - Only return members with at least one invoice in one of these statuses. A quote is a `draft` invoice. An overdue invoice is `open`. Legacy invoices do not count. A search that takes over 5 seconds returns a 400. Requires `payment:basic:read`.
    /// * `membership_status` - `active` returns members holding at least one membership that currently grants access; `inactive` returns members holding at least one membership that does not. Combined with `product_ids`, `variant_ids`, or `promo_code_ids`, one membership must match all of them.
    /// * `product_ids` - Only return members holding a membership to one of these products, prefixed `prod_`. Unknown IDs match nothing.
    /// * `variant_ids` - Only return members holding a membership on one of these variants, prefixed `plan_`. Unknown IDs match nothing.
    /// * `promo_code_ids` - Only return members holding a membership bought with one of these promo codes, prefixed `promo_`. Unknown IDs match nothing.
    /// * `affiliate_id` - Only return members this affiliate referred, prefixed `aff_`. Requires `affiliate:basic:read` and sorts by `created_at` only. Unknown IDs match nothing.
    /// * `buyer_account_ids` - Only return members bought by these accounts, prefixed `biz_`. Unknown IDs match nothing.
    /// * `metadata` - JSON-encoded object of key and value pairs. Only returns members whose own metadata holds every pair with exactly that value, for example `{"utm_source":"twitter"}`. Takes up to 5 keys. Only the account's newest 50,000 members are searched, and a search that takes over 5 seconds returns a 400. Stored numbers and true or false values match their text. Nested query keys such as `metadata[utm_source]=twitter` also work.
    /// * `support_status` - Only return customers whose support chat with the account is in this state. `needs_reply` means the customer wrote last and the chat is unresolved. `responded` means the team wrote last and the chat is unresolved. `resolved` means the chat was resolved. Combines with the other filters. Requires `support_chat:read`.
    /// * `banned` - `true` returns only members banned from the whole account. `false` returns only members without such a ban. A ban from one product does not count.
    /// * `query` - Search members by name or username. An exact email address also matches when the credential holds the member:email:read scope. A phone number that matches returns only those members when the credential holds the member:phone:read scope. Numbers collected at checkout or imported into member metadata are searched on the account's newest 50,000 members. A phone search that takes over 5 seconds returns a 400, and more than 120 phone searches a minute return a 429.
    /// * `created_after` - Only members who joined after this ISO 8601 timestamp.
    /// * `created_before` - Only members who joined before this ISO 8601 timestamp.
    /// * `order` - Sort field. `most_recent_action_at` and `last_activity_at` place members without one first when ascending and last when descending. `needs_reply` lists customers awaiting a support reply first, ordered by their latest qualifying message. Other members follow in last-activity order. Direction applies within each group. Requires `support_chat:read`.
    /// * `direction` - Sort direction.
    /// * `first` - Number of results to return from the start of the range.
    /// * `after` - Return results after this cursor. Use `page_info.end_cursor` from the previous response to fetch the next page.
    /// * `last` - Number of results to return from the end of the range.
    /// * `before` - Return results before this cursor. Use `page_info.start_cursor` from the previous response to fetch the previous page.
    /// * `include_total_count` - Set to `true` to return the number of matching results in `page_info.total_count`. Send `first=0` as well to return the count without any results.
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
    ///         .members
    ///         .list(
    ///             &MembersListQueryRequest {
    ///                 user_ids: vec![Some("user_xxxxxxxxxxxxxx".to_string())],
    ///                 countries: vec![Some("CR".to_string())],
    ///                 states: vec![Some("TX".to_string())],
    ///                 cities: vec![Some("San José".to_string())],
    ///                 time_zone: Some("America/Costa_Rica".to_string()),
    ///                 locale: Some("es".to_string()),
    ///                 usd_total_spent: Some(0.0),
    ///                 usd_total_spent_min: Some(10.5),
    ///                 usd_total_spent_max: Some(100.0),
    ///                 product_ids: vec![Some("prod_xxxxxxxxxxxxx".to_string())],
    ///                 variant_ids: vec![Some("plan_xxxxxxxxxxxxx".to_string())],
    ///                 promo_code_ids: vec![Some("promo_xxxxxxxxxxxx".to_string())],
    ///                 affiliate_id: Some("aff_xxxxxxxxxxxxxx".to_string()),
    ///                 buyer_account_ids: vec![Some("biz_xxxxxxxxxxxxxx".to_string())],
    ///                 account_id: None,
    ///                 access_level: None,
    ///                 status: None,
    ///                 most_recent_actions: vec![],
    ///                 invoice_statuses: vec![],
    ///                 membership_status: None,
    ///                 metadata: None,
    ///                 support_status: None,
    ///                 banned: None,
    ///                 query: None,
    ///                 created_after: None,
    ///                 created_before: None,
    ///                 order: None,
    ///                 direction: None,
    ///                 first: None,
    ///                 after: None,
    ///                 last: None,
    ///                 before: None,
    ///                 include_total_count: None,
    ///             },
    ///             None,
    ///         )
    ///         .await;
    /// }
    /// ```
    pub async fn list(
        &self,
        request: &MembersListQueryRequest,
        options: Option<RequestOptions>,
    ) -> Result<ListMembersResponse, ApiError> {
        let options = {
            let mut o = options.unwrap_or_default();
            o.additional_headers
                .entry("Api-Version-Date".to_string())
                .or_insert_with(|| "2026-12-30".to_string());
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
                "members",
                None,
                QueryBuilder::new()
                    .string("account_id", request.account_id.clone())
                    .serialize("access_level", request.access_level.clone())
                    .serialize("status", request.status.clone())
                    .string_array("user_ids", request.user_ids.clone())
                    .string_array("countries", request.countries.clone())
                    .string_array("states", request.states.clone())
                    .string_array("cities", request.cities.clone())
                    .string("time_zone", request.time_zone.clone())
                    .string("locale", request.locale.clone())
                    .float("usd_total_spent", request.usd_total_spent.clone())
                    .float("usd_total_spent_min", request.usd_total_spent_min.clone())
                    .float("usd_total_spent_max", request.usd_total_spent_max.clone())
                    .serialize_array("most_recent_actions", request.most_recent_actions.clone())
                    .serialize_array("invoice_statuses", request.invoice_statuses.clone())
                    .serialize("membership_status", request.membership_status.clone())
                    .string_array("product_ids", request.product_ids.clone())
                    .string_array("variant_ids", request.variant_ids.clone())
                    .string_array("promo_code_ids", request.promo_code_ids.clone())
                    .string("affiliate_id", request.affiliate_id.clone())
                    .string_array("buyer_account_ids", request.buyer_account_ids.clone())
                    .string("metadata", request.metadata.clone())
                    .serialize("support_status", request.support_status.clone())
                    .bool("banned", request.banned.clone())
                    .structured_query("query", request.query.clone())
                    .string("created_after", request.created_after.clone())
                    .string("created_before", request.created_before.clone())
                    .serialize("order", request.order.clone())
                    .serialize("direction", request.direction.clone())
                    .int("first", request.first.clone())
                    .string("after", request.after.clone())
                    .int("last", request.last.clone())
                    .string("before", request.before.clone())
                    .bool("include_total_count", request.include_total_count.clone())
                    .build(),
                options,
            )
            .await
    }

    pub async fn list_paginated(
        &self,
        request: &MembersListQueryRequest,
        options: Option<RequestOptions>,
    ) -> Result<AsyncPaginator<serde_json::Value>, ApiError> {
        let http_client = std::sync::Arc::new(self.http_client.clone());
        let base_query_params = QueryBuilder::new()
            .string("account_id", request.account_id.clone())
            .serialize("access_level", request.access_level.clone())
            .serialize("status", request.status.clone())
            .string_array("user_ids", request.user_ids.clone())
            .string_array("countries", request.countries.clone())
            .string_array("states", request.states.clone())
            .string_array("cities", request.cities.clone())
            .string("time_zone", request.time_zone.clone())
            .string("locale", request.locale.clone())
            .float("usd_total_spent", request.usd_total_spent.clone())
            .float("usd_total_spent_min", request.usd_total_spent_min.clone())
            .float("usd_total_spent_max", request.usd_total_spent_max.clone())
            .serialize_array("most_recent_actions", request.most_recent_actions.clone())
            .serialize_array("invoice_statuses", request.invoice_statuses.clone())
            .serialize("membership_status", request.membership_status.clone())
            .string_array("product_ids", request.product_ids.clone())
            .string_array("variant_ids", request.variant_ids.clone())
            .string_array("promo_code_ids", request.promo_code_ids.clone())
            .string("affiliate_id", request.affiliate_id.clone())
            .string_array("buyer_account_ids", request.buyer_account_ids.clone())
            .string("metadata", request.metadata.clone())
            .serialize("support_status", request.support_status.clone())
            .bool("banned", request.banned.clone())
            .structured_query("query", request.query.clone())
            .string("created_after", request.created_after.clone())
            .string("created_before", request.created_before.clone())
            .serialize("order", request.order.clone())
            .serialize("direction", request.direction.clone())
            .int("first", request.first.clone())
            .int("last", request.last.clone())
            .string("before", request.before.clone())
            .bool("include_total_count", request.include_total_count.clone())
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
                            "members",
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

    /// Adds a person to an account as a member. If the person is already a member of the account, that member is returned unchanged.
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
    ///     client
    ///         .members
    ///         .create(
    ///             &CreateMembersRequest {
    ///                 email: "dana@shinetime.example".to_string(),
    ///                 account_id: None,
    ///                 name: None,
    ///             },
    ///             None,
    ///         )
    ///         .await;
    /// }
    /// ```
    pub async fn create(
        &self,
        request: &CreateMembersRequest,
        options: Option<RequestOptions>,
    ) -> Result<Member, ApiError> {
        let options = {
            let mut o = options.unwrap_or_default();
            o.additional_headers
                .entry("Api-Version-Date".to_string())
                .or_insert_with(|| "2026-12-30".to_string());
            Some(o)
        };
        let base_url = self
            .http_client
            .config()
            .service_url(|environment| environment.api_url());
        self.http_client
            .execute_request_with_base_url(
                base_url,
                Method::POST,
                "members",
                Some(serde_json::to_value(request).map_err(ApiError::Serialization)?),
                None,
                options,
            )
            .await
    }

    /// Retrieves a member by ID. Accessible to the account and to the member's own user.
    ///
    /// # Arguments
    ///
    /// * `id` - Member ID (`mber_` tag).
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
    ///     client.members.retrieve(&"id".to_string(), None).await;
    /// }
    /// ```
    pub async fn retrieve(
        &self,
        id: &str,
        options: Option<RequestOptions>,
    ) -> Result<Member, ApiError> {
        let options = {
            let mut o = options.unwrap_or_default();
            o.additional_headers
                .entry("Api-Version-Date".to_string())
                .or_insert_with(|| "2026-12-30".to_string());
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
                &format!("members/{}", id),
                None,
                None,
                options,
            )
            .await
    }

    /// Updates a member.
    ///
    /// # Arguments
    ///
    /// * `id` - Member ID (`mber_` tag).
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
    ///         .members
    ///         .update(
    ///             &"id".to_string(),
    ///             &UpdateMembersRequest {
    ///                 ..Default::default()
    ///             },
    ///             None,
    ///         )
    ///         .await;
    /// }
    /// ```
    pub async fn update(
        &self,
        id: &str,
        request: &UpdateMembersRequest,
        options: Option<RequestOptions>,
    ) -> Result<Member, ApiError> {
        let options = {
            let mut o = options.unwrap_or_default();
            o.additional_headers
                .entry("Api-Version-Date".to_string())
                .or_insert_with(|| "2026-12-30".to_string());
            Some(o)
        };
        let base_url = self
            .http_client
            .config()
            .service_url(|environment| environment.api_url());
        self.http_client
            .execute_request_with_base_url(
                base_url,
                Method::PATCH,
                &format!("members/{}", id),
                Some(serde_json::to_value(request).map_err(ApiError::Serialization)?),
                None,
                options,
            )
            .await
    }

    /// Bans a member from the account or from one product. A ban from the account stops the member from buying again and ends their memberships. Their memberships end in the background, so the response can still show `status: joined`. Retrieve the member to see `status` change to `left` once every membership has ended. A ban from one product stops them from buying that product. Team members cannot be banned. Banning a member who is already banned from the account, or from the product named, changes nothing.
    ///
    /// # Arguments
    ///
    /// * `id` - Member ID, prefixed `mber_`.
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
    ///         .members
    ///         .ban(
    ///             &"id".to_string(),
    ///             &BanMembersRequest {
    ///                 custom_reason: Some("Posted the same link in every channel.".to_string()),
    ///                 reason: Some(BanMembersRequestReason::Spamming),
    ///                 ..Default::default()
    ///             },
    ///             None,
    ///         )
    ///         .await;
    /// }
    /// ```
    pub async fn ban(
        &self,
        id: &str,
        request: &BanMembersRequest,
        options: Option<RequestOptions>,
    ) -> Result<Member, ApiError> {
        let options = {
            let mut o = options.unwrap_or_default();
            o.additional_headers
                .entry("Api-Version-Date".to_string())
                .or_insert_with(|| "2026-12-30".to_string());
            Some(o)
        };
        let base_url = self
            .http_client
            .config()
            .service_url(|environment| environment.api_url());
        self.http_client
            .execute_request_with_base_url(
                base_url,
                Method::POST,
                &format!("members/{}/ban", id),
                Some(serde_json::to_value(request).map_err(ApiError::Serialization)?),
                None,
                options,
            )
            .await
    }

    /// Removes a member's bans on the account. The member can buy again. Memberships that the ban ended stay ended.
    ///
    /// # Arguments
    ///
    /// * `id` - Member ID, prefixed `mber_`.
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
    ///         .members
    ///         .unban(
    ///             &"id".to_string(),
    ///             &UnbanMembersRequest {
    ///                 ..Default::default()
    ///             },
    ///             None,
    ///         )
    ///         .await;
    /// }
    /// ```
    pub async fn unban(
        &self,
        id: &str,
        request: &UnbanMembersRequest,
        options: Option<RequestOptions>,
    ) -> Result<Member, ApiError> {
        let options = {
            let mut o = options.unwrap_or_default();
            o.additional_headers
                .entry("Api-Version-Date".to_string())
                .or_insert_with(|| "2026-12-30".to_string());
            Some(o)
        };
        let base_url = self
            .http_client
            .config()
            .service_url(|environment| environment.api_url());
        self.http_client
            .execute_request_with_base_url(
                base_url,
                Method::POST,
                &format!("members/{}/unban", id),
                Some(serde_json::to_value(request).map_err(ApiError::Serialization)?),
                None,
                options,
            )
            .await
    }

    /// Unsubscribes a member from the account's marketing communications with the token from their unsubscribe link. Inboxes post here directly for one-click unsubscribe (RFC 8058).
    ///
    /// # Arguments
    ///
    /// * `id` - The member to unsubscribe, prefixed `mber_`.
    /// * `token` - The token from the member's unsubscribe link.
    /// * `options` - Additional request options such as headers, timeout, etc.
    ///
    /// # Returns
    ///
    /// Empty response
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
    ///         .members
    ///         .unsubscribe(
    ///             &"id".to_string(),
    ///             &UnsubscribeQueryRequest {
    ///                 token: "token".to_string(),
    ///             },
    ///             None,
    ///         )
    ///         .await;
    /// }
    /// ```
    pub async fn unsubscribe(
        &self,
        id: &str,
        request: &UnsubscribeQueryRequest,
        options: Option<RequestOptions>,
    ) -> Result<(), ApiError> {
        let options = {
            let mut o = options.unwrap_or_default();
            o.additional_headers
                .entry("Api-Version-Date".to_string())
                .or_insert_with(|| "2026-12-30".to_string());
            Some(o)
        };
        let base_url = self
            .http_client
            .config()
            .service_url(|environment| environment.api_url());
        self.http_client
            .execute_request_with_base_url(
                base_url,
                Method::POST,
                &format!("members/{}/unsubscribe", id),
                None,
                QueryBuilder::new()
                    .string("token", request.token.clone())
                    .build(),
                options,
            )
            .await
    }
}
