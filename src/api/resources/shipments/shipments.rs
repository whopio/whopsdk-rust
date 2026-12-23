use crate::api::*;
use crate::{ApiError, ClientConfig, HttpClient, QueryBuilder, RequestOptions};
use crate::{AsyncPaginator, PaginationResult};
use reqwest::Method;

pub struct ShipmentsClient {
    pub http_client: HttpClient,
}

impl ShipmentsClient {
    pub fn new(config: ClientConfig) -> Result<Self, ApiError> {
        Ok(Self {
            http_client: HttpClient::new(config.clone())?,
        })
    }

    /// Lists an account's shipments. With `user_id` set to `me`, lists the shipments of the payments the authenticated user made instead.
    ///
    /// # Arguments
    ///
    /// * `account_id` - The account to list shipments for. Defaults to the acting account. With `user_id`, only the user's shipments from this account.
    /// * `status` - Filter to shipments with this delivery status.
    /// * `payment_id` - Only shipments fulfilling these payments, each prefixed `pay_`. Repeat the parameter to pass several, up to 100 per request — one paginated list covers all of them.
    /// * `membership_id` - Only shipments for this membership's order, prefixed `mem_`.
    /// * `user_id` - `me` lists the shipments of the payments the authenticated user made, across all accounts, and needs a user credential. A user ID, prefixed `user_`, narrows the account's shipments to that buyer's payments.
    /// * `created_before` - Return shipments created before this ISO 8601 timestamp.
    /// * `created_after` - Return shipments created after this ISO 8601 timestamp.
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
    ///         .shipments
    ///         .list(
    ///             &ShipmentsListQueryRequest {
    ///                 payment_id: vec![Some("pay_xxxxxxxxxxxxxx".to_string())],
    ///                 membership_id: Some("mem_xxxxxxxxxxxxxx".to_string()),
    ///                 user_id: Some("me".to_string()),
    ///                 account_id: None,
    ///                 status: None,
    ///                 created_before: None,
    ///                 created_after: None,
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
        request: &ShipmentsListQueryRequest,
        options: Option<RequestOptions>,
    ) -> Result<ListShipmentsResponse, ApiError> {
        let options = {
            let mut o = options.unwrap_or_default();
            o.additional_headers
                .entry("Api-Version-Date".to_string())
                .or_insert_with(|| "2026-12-23".to_string());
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
                "shipments",
                None,
                QueryBuilder::new()
                    .string("account_id", request.account_id.clone())
                    .serialize("status", request.status.clone())
                    .string_array("payment_id", request.payment_id.clone())
                    .string("membership_id", request.membership_id.clone())
                    .string("user_id", request.user_id.clone())
                    .string("created_before", request.created_before.clone())
                    .string("created_after", request.created_after.clone())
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
        request: &ShipmentsListQueryRequest,
        options: Option<RequestOptions>,
    ) -> Result<AsyncPaginator<serde_json::Value>, ApiError> {
        let http_client = std::sync::Arc::new(self.http_client.clone());
        let base_query_params = QueryBuilder::new()
            .string("account_id", request.account_id.clone())
            .serialize("status", request.status.clone())
            .string_array("payment_id", request.payment_id.clone())
            .string("membership_id", request.membership_id.clone())
            .string("user_id", request.user_id.clone())
            .string("created_before", request.created_before.clone())
            .string("created_after", request.created_after.clone())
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
                            "shipments",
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

    /// Creates a shipment with an external tracking number or a Whop label. For a Whop label, pass `label.rate_id` and the same lines you quoted. Use `label.variant_id` and `label.seller_account_id` for the payment element. Create the checkout session with `label.checkout_configuration_id` to link the payment to this shipment. An unpaid shipment expires after an hour. The box carries the named lines, such as part of an order, or a checkout and its add-ons. All lines must be on paid payments of one order: one membership, or one payment without a membership. The shipment lists each payment it carries in `payment_ids`. When the account already has a box with this tracking number on the same order, the lines join that shipment. For a line that shipment already carries, a request without `quantity` adds the units left to ship. A request with `quantity` leaves that line as it is, so a repeated request changes nothing. To change a line's units, update the shipment. Otherwise each call creates a new shipment and never replaces tracking. One tracking number can cover up to 50 orders. A line item whose `id` is `null` can't be shipped.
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
    ///         .shipments
    ///         .create(
    ///             &CreateShipmentsRequest {
    ///                 label: CreateShipmentsRequestLabel {
    ///                     ..Default::default()
    ///                 },
    ///                 line_items: vec![CreateShipmentsRequestLineItemsItem {
    ///                     line_item_id: "li_xxxxxxxxxxxxxx".to_string(),
    ///                     ..Default::default()
    ///                 }],
    ///                 account_id: None,
    ///             },
    ///             None,
    ///         )
    ///         .await;
    /// }
    /// ```
    pub async fn create(
        &self,
        request: &CreateShipmentsRequest,
        options: Option<RequestOptions>,
    ) -> Result<Shipment, ApiError> {
        let options = {
            let mut o = options.unwrap_or_default();
            o.additional_headers
                .entry("Api-Version-Date".to_string())
                .or_insert_with(|| "2026-12-23".to_string());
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
                "shipments",
                Some(serde_json::to_value(request).map_err(ApiError::Serialization)?),
                None,
                options,
            )
            .await
    }

    /// Finds the delivery for a purchase from an account with customer tracking turned on, using exactly one order or tracking number plus the buyer's current receipt email. No authentication is required and no sign-in or session is created. Email matching ignores case and surrounding whitespace, but dots and +tags must match. Every miss returns the same 404: an unknown account, tracking turned off, a wrong number or email, an unpaid order or a purchase with nothing to ship. `shipment` is `null` while a paid physical purchase has no tracking yet, unless it has been fully refunded. Limited to 10 attempts per hour per order or tracking number within the account, and 30 attempts per five minutes per client IP and per email within the account. Responses are never cached or replayed with Idempotency-Key.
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
    ///         .shipments
    ///         .lookup(
    ///             &LookupShipmentsRequest {
    ///                 account_id: "biz_xxxxxxxxxxxxxx".to_string(),
    ///                 email: "marcus@shinetime.example".to_string(),
    ///                 order_number: None,
    ///                 tracking_number: None,
    ///             },
    ///             None,
    ///         )
    ///         .await;
    /// }
    /// ```
    pub async fn lookup(
        &self,
        request: &LookupShipmentsRequest,
        options: Option<RequestOptions>,
    ) -> Result<ShipmentLookup, ApiError> {
        let options = {
            let mut o = options.unwrap_or_default();
            o.additional_headers
                .entry("Api-Version-Date".to_string())
                .or_insert_with(|| "2026-12-23".to_string());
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
                "shipments/lookup",
                Some(serde_json::to_value(request).map_err(ApiError::Serialization)?),
                None,
                options,
            )
            .await
    }

    /// Quotes rates to the shipping address without reserving items or charging for a label. Pass either `line_items` or `shipment_id`. Pass the selected `id` as `label.rate_id` to create or update the shipment within 30 minutes.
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
    ///         .shipments
    ///         .create_quote(
    ///             &CreateQuoteShipmentsRequest {
    ///                 parcel: CreateQuoteShipmentsRequestParcel {
    ///                     dimension_unit: CreateQuoteShipmentsRequestParcelDimensionUnit::In,
    ///                     height: None,
    ///                     length: 6.0,
    ///                     package_type: None,
    ///                     weight: 16.0,
    ///                     weight_unit: CreateQuoteShipmentsRequestParcelWeightUnit::Oz,
    ///                     width: 6.0,
    ///                 },
    ///                 ship_from: CreateQuoteShipmentsRequestShipFrom {
    ///                     city: "San Francisco".to_string(),
    ///                     country: CreateQuoteShipmentsRequestShipFromCountry::Us,
    ///                     line1: "1 Market St".to_string(),
    ///                     line2: None,
    ///                     name: "Shop".to_string(),
    ///                     phone: None,
    ///                     postal_code: "94105".to_string(),
    ///                     state: "CA".to_string(),
    ///                 },
    ///                 account_id: None,
    ///                 line_items: None,
    ///                 shipment_id: None,
    ///             },
    ///             None,
    ///         )
    ///         .await;
    /// }
    /// ```
    pub async fn create_quote(
        &self,
        request: &CreateQuoteShipmentsRequest,
        options: Option<RequestOptions>,
    ) -> Result<CreateQuoteShipmentsResponse, ApiError> {
        let options = {
            let mut o = options.unwrap_or_default();
            o.additional_headers
                .entry("Api-Version-Date".to_string())
                .or_insert_with(|| "2026-12-23".to_string());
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
                "shipments/quotes",
                Some(serde_json::to_value(request).map_err(ApiError::Serialization)?),
                None,
                options,
            )
            .await
    }

    /// Retrieves a shipment by its ID, or by the ID of the payment it fulfills.
    ///
    /// # Arguments
    ///
    /// * `id` - The shipment id (`ship_`), or the payment id (`pay_`) it fulfills.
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
    ///     client.shipments.retrieve(&"id".to_string(), None).await;
    /// }
    /// ```
    pub async fn retrieve(
        &self,
        id: &str,
        options: Option<RequestOptions>,
    ) -> Result<Shipment, ApiError> {
        let options = {
            let mut o = options.unwrap_or_default();
            o.additional_headers
                .entry("Api-Version-Date".to_string())
                .or_insert_with(|| "2026-12-23".to_string());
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
                &format!("shipments/{}", id),
                None,
                None,
                options,
            )
            .await
    }

    /// Updates a shipment's label or contents. Pass `label.rate_id` from a quote for this shipment to request a Whop label. A new rate replaces any unpaid checkout. If the checkout expires, the previous external label returns. Update the contents separately before requesting a quote. A new tracking number re-tracks the shipment with the carrier. It is refused when another shipment of the same order already has that number. One tracking number can cover up to 50 orders. Pass `line_items` to replace what the box carries.
    ///
    /// # Arguments
    ///
    /// * `id` - The shipment id (`ship_`), or the payment id (`pay_`) it fulfills.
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
    ///         .shipments
    ///         .update(
    ///             &"id".to_string(),
    ///             &UpdateShipmentsRequest {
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
        request: &UpdateShipmentsRequest,
        options: Option<RequestOptions>,
    ) -> Result<Shipment, ApiError> {
        let options = {
            let mut o = options.unwrap_or_default();
            o.additional_headers
                .entry("Api-Version-Date".to_string())
                .or_insert_with(|| "2026-12-23".to_string());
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
                &format!("shipments/{}", id),
                Some(serde_json::to_value(request).map_err(ApiError::Serialization)?),
                None,
                options,
            )
            .await
    }

    /// Voids a purchased label that the carrier has not scanned yet. The label's payment is refunded and the shipment is cancelled and removed. Needs the same permission as buying the label.
    ///
    /// # Arguments
    ///
    /// * `id` - The shipment id (`ship_`).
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
    ///     client.shipments.void_label(&"id".to_string(), None).await;
    /// }
    /// ```
    pub async fn void_label(
        &self,
        id: &str,
        options: Option<RequestOptions>,
    ) -> Result<Shipment, ApiError> {
        let options = {
            let mut o = options.unwrap_or_default();
            o.additional_headers
                .entry("Api-Version-Date".to_string())
                .or_insert_with(|| "2026-12-23".to_string());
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
                &format!("shipments/{}/void_label", id),
                None,
                None,
                options,
            )
            .await
    }
}
