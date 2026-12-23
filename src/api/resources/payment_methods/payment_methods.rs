use crate::api::*;
use crate::{ApiError, ClientConfig, HttpClient, QueryBuilder, RequestOptions};
use crate::{AsyncPaginator, PaginationResult};
use reqwest::Method;

pub struct PaymentMethodsClient {
    pub http_client: HttpClient,
}

impl PaymentMethodsClient {
    pub fn new(config: ClientConfig) -> Result<Self, ApiError> {
        Ok(Self {
            http_client: HttpClient::new(config.clone())?,
        })
    }

    /// Lists saved payment methods, newest first. Pass `member_id` for a member's wallet, or `account_id` for the account's own wallet. Pass neither to list your own saved payment methods.
    ///
    /// # Arguments
    ///
    /// * `member_id` - The member whose wallet to list, prefixed `mber_`. Provide this or `account_id`, not both.
    /// * `account_id` - The account whose own wallet to list, prefixed `biz_`. Provide this or `member_id`, not both.
    /// * `created_before` - Only payment methods saved before this ISO 8601 timestamp.
    /// * `created_after` - Only payment methods saved after this ISO 8601 timestamp.
    /// * `future_usage` - Only payment methods that can be charged this way. `on_session` leaves out saved Apple Pay and Google Pay cards. They cannot be charged again while the buyer is present. `off_session` keeps every saved payment method.
    /// * `payment_method_types` - Only payment methods of these types. Pass the eligible `type` values from the payment method types catalogue, so the list holds only methods the purchase can take.
    /// * `card_brands` - Only cards on these networks, such as the networks the seller accepts. Payment methods that are not cards are not filtered.
    /// * `card_funding_types` - Only cards funded this way. A card with an unknown funding type is left out. Payment methods that are not cards are not filtered.
    /// * `has_payer_document` - Filter cards by whether they have the payer identity document that their payment provider requires. Payment methods that are not cards are not filtered.
    /// * `billing_address_level` - Only cards whose saved billing address meets this level. Pass the `billing_address_collection` of the checkout session. `minimal` needs a country, and a postal code if the country uses postal codes. `full` also needs the complete address for that country. In a country where cards need no full billing address, `full` is the same as `minimal`. `none` keeps every card. Payment methods that are not cards are not filtered.
    /// * `expired` - Filter by expiry. Only a card can expire. `false` keeps every payment method that is not past its expiration month, and `true` returns only expired cards.
    /// * `broken` - Filter by whether the saved payment method can no longer be charged, such as a vault entry that its provider closed.
    /// * `order` - The field to sort by.
    /// * `direction` - The sort direction.
    /// * `first` - Number of results to return from the start of the range.
    /// * `after` - Return results after this cursor. Use `page_info.end_cursor` from the previous response to fetch the next page.
    /// * `last` - Number of results to return from the end of the range.
    /// * `before` - Return results before this cursor. Use `page_info.start_cursor` from the previous response to fetch the previous page.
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
    ///         .payment_methods
    ///         .list(
    ///             &PaymentMethodsListQueryRequest {
    ///                 member_id: None,
    ///                 account_id: None,
    ///                 created_before: None,
    ///                 created_after: None,
    ///                 future_usage: None,
    ///                 payment_method_types: vec![],
    ///                 card_brands: vec![],
    ///                 card_funding_types: vec![],
    ///                 has_payer_document: None,
    ///                 billing_address_level: None,
    ///                 expired: None,
    ///                 broken: None,
    ///                 order: None,
    ///                 direction: None,
    ///                 first: None,
    ///                 after: None,
    ///                 last: None,
    ///                 before: None,
    ///             },
    ///             None,
    ///         )
    ///         .await;
    /// }
    /// ```
    pub async fn list(
        &self,
        request: &PaymentMethodsListQueryRequest,
        options: Option<RequestOptions>,
    ) -> Result<ListPaymentMethodsResponse, ApiError> {
        let options = {
            let mut o = options.unwrap_or_default();
            o.additional_headers
                .entry("Api-Version-Date".to_string())
                .or_insert_with(|| "2026-12-22-1".to_string());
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
                "payment_methods",
                None,
                QueryBuilder::new()
                    .string("member_id", request.member_id.clone())
                    .string("account_id", request.account_id.clone())
                    .datetime("created_before", request.created_before.clone())
                    .datetime("created_after", request.created_after.clone())
                    .serialize("future_usage", request.future_usage.clone())
                    .serialize_array("payment_method_types", request.payment_method_types.clone())
                    .serialize_array("card_brands", request.card_brands.clone())
                    .serialize_array("card_funding_types", request.card_funding_types.clone())
                    .bool("has_payer_document", request.has_payer_document.clone())
                    .serialize(
                        "billing_address_level",
                        request.billing_address_level.clone(),
                    )
                    .bool("expired", request.expired.clone())
                    .bool("broken", request.broken.clone())
                    .serialize("order", request.order.clone())
                    .serialize("direction", request.direction.clone())
                    .int("first", request.first.clone())
                    .string("after", request.after.clone())
                    .int("last", request.last.clone())
                    .string("before", request.before.clone())
                    .build(),
                options,
            )
            .await
    }

    pub async fn list_paginated(
        &self,
        request: &PaymentMethodsListQueryRequest,
        options: Option<RequestOptions>,
    ) -> Result<AsyncPaginator<serde_json::Value>, ApiError> {
        let http_client = std::sync::Arc::new(self.http_client.clone());
        let base_query_params = QueryBuilder::new()
            .string("member_id", request.member_id.clone())
            .string("account_id", request.account_id.clone())
            .datetime("created_before", request.created_before.clone())
            .datetime("created_after", request.created_after.clone())
            .serialize("future_usage", request.future_usage.clone())
            .serialize_array("payment_method_types", request.payment_method_types.clone())
            .serialize_array("card_brands", request.card_brands.clone())
            .serialize_array("card_funding_types", request.card_funding_types.clone())
            .bool("has_payer_document", request.has_payer_document.clone())
            .serialize(
                "billing_address_level",
                request.billing_address_level.clone(),
            )
            .bool("expired", request.expired.clone())
            .bool("broken", request.broken.clone())
            .serialize("order", request.order.clone())
            .serialize("direction", request.direction.clone())
            .int("first", request.first.clone())
            .int("last", request.last.clone())
            .string("before", request.before.clone())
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
                            "payment_methods",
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

    /// Retrieves a saved payment method. Pass `member_id` or `account_id` to look in that wallet. Pass neither to look in your own saved payment methods.
    ///
    /// # Arguments
    ///
    /// * `id` - The ID of the payment method, prefixed `payt_`.
    /// * `member_id` - The member whose wallet holds the payment method, prefixed `mber_`. Provide this or `account_id`, not both.
    /// * `account_id` - The account whose own wallet holds the payment method, prefixed `biz_`. Provide this or `member_id`, not both.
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
    ///         .payment_methods
    ///         .retrieve(
    ///             &"id".to_string(),
    ///             &PaymentMethodsRetrieveQueryRequest {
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
        request: &PaymentMethodsRetrieveQueryRequest,
        options: Option<RequestOptions>,
    ) -> Result<PaymentMethod, ApiError> {
        let options = {
            let mut o = options.unwrap_or_default();
            o.additional_headers
                .entry("Api-Version-Date".to_string())
                .or_insert_with(|| "2026-12-22-1".to_string());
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
                &format!("payment_methods/{}", id),
                None,
                QueryBuilder::new()
                    .string("member_id", request.member_id.clone())
                    .string("account_id", request.account_id.clone())
                    .build(),
                options,
            )
            .await
    }

    /// Deletes a saved payment method. Pass `member_id` to remove it from that member's wallet. Pass nothing to delete one of your own. A payment method on an active subscription cannot be deleted.
    ///
    /// # Arguments
    ///
    /// * `id` - The ID of the payment method, prefixed `payt_`.
    /// * `member_id` - The member whose wallet to remove the payment method from, prefixed `mber_`.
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
    ///         .payment_methods
    ///         .delete_payment_method(
    ///             &"id".to_string(),
    ///             &DeletePaymentMethodQueryRequest {
    ///                 ..Default::default()
    ///             },
    ///             None,
    ///         )
    ///         .await;
    /// }
    /// ```
    pub async fn delete_payment_method(
        &self,
        id: &str,
        request: &DeletePaymentMethodQueryRequest,
        options: Option<RequestOptions>,
    ) -> Result<DeletePaymentMethodResponse, ApiError> {
        let options = {
            let mut o = options.unwrap_or_default();
            o.additional_headers
                .entry("Api-Version-Date".to_string())
                .or_insert_with(|| "2026-12-22-1".to_string());
            Some(o)
        };
        let base_url = self
            .http_client
            .config()
            .service_url(|environment| environment.api_url());
        self.http_client
            .execute_request_with_base_url(
                base_url,
                Method::DELETE,
                &format!("payment_methods/{}", id),
                None,
                QueryBuilder::new()
                    .string("member_id", request.member_id.clone())
                    .build(),
                options,
            )
            .await
    }
}
