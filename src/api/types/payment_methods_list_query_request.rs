pub use crate::prelude::*;

/// Query parameters for list
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct PaymentMethodsListQueryRequest {
    /// The member whose wallet to list, prefixed `mber_`. Provide this or `account_id`, not both.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub member_id: Option<String>,
    /// The account whose own wallet to list, prefixed `biz_`. Provide this or `member_id`, not both.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub account_id: Option<String>,
    /// Only payment methods saved before this ISO 8601 timestamp.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    #[serde(with = "crate::core::flexible_datetime::offset::option")]
    pub created_before: Option<DateTime<FixedOffset>>,
    /// Only payment methods saved after this ISO 8601 timestamp.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    #[serde(with = "crate::core::flexible_datetime::offset::option")]
    pub created_after: Option<DateTime<FixedOffset>>,
    /// Only payment methods that can be charged this way. `on_session` leaves out saved Apple Pay and Google Pay cards. They cannot be charged again while the buyer is present. `off_session` keeps every saved payment method.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub future_usage: Option<ListPaymentMethodsRequestFutureUsage>,
    /// Only payment methods of these types. Pass the eligible `type` values from the payment method types catalogue, so the list holds only methods the purchase can take.
    #[serde(default)]
    pub payment_method_types: Vec<Option<PaymentMethodTypes>>,
    /// Only cards on these networks, such as the networks the seller accepts. Payment methods that are not cards are not filtered.
    #[serde(default)]
    pub card_brands: Vec<Option<CardBrands>>,
    /// Only cards funded this way. A card with an unknown funding type is left out. Payment methods that are not cards are not filtered.
    #[serde(default)]
    pub card_funding_types: Vec<Option<CardFundingTypes>>,
    /// Filter cards by whether they have the payer identity document that their payment provider requires. Payment methods that are not cards are not filtered.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub has_payer_document: Option<bool>,
    /// Only cards whose saved billing address meets this level. Pass the `billing_address_collection` of the checkout session. `minimal` needs a country, and a postal code if the country uses postal codes. `full` also needs the complete address for that country. In a country where cards need no full billing address, `full` is the same as `minimal`. `none` keeps every card. Payment methods that are not cards are not filtered.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub billing_address_level: Option<ListPaymentMethodsRequestBillingAddressLevel>,
    /// Filter by expiry. Only a card can expire. `false` keeps every payment method that is not past its expiration month, and `true` returns only expired cards.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub expired: Option<bool>,
    /// Filter by whether the saved payment method can no longer be charged, such as a vault entry that its provider closed.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub broken: Option<bool>,
    /// The field to sort by.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub order: Option<ListPaymentMethodsRequestOrder>,
    /// The sort direction.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub direction: Option<ListPaymentMethodsRequestDirection>,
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
}

impl PaymentMethodsListQueryRequest {
    pub fn builder() -> PaymentMethodsListQueryRequestBuilder {
        <PaymentMethodsListQueryRequestBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct PaymentMethodsListQueryRequestBuilder {
    member_id: Option<String>,
    account_id: Option<String>,
    created_before: Option<DateTime<FixedOffset>>,
    created_after: Option<DateTime<FixedOffset>>,
    future_usage: Option<ListPaymentMethodsRequestFutureUsage>,
    payment_method_types: Option<Vec<Option<PaymentMethodTypes>>>,
    card_brands: Option<Vec<Option<CardBrands>>>,
    card_funding_types: Option<Vec<Option<CardFundingTypes>>>,
    has_payer_document: Option<bool>,
    billing_address_level: Option<ListPaymentMethodsRequestBillingAddressLevel>,
    expired: Option<bool>,
    broken: Option<bool>,
    order: Option<ListPaymentMethodsRequestOrder>,
    direction: Option<ListPaymentMethodsRequestDirection>,
    first: Option<i64>,
    after: Option<String>,
    last: Option<i64>,
    before: Option<String>,
}

impl PaymentMethodsListQueryRequestBuilder {
    pub fn member_id(mut self, value: impl Into<String>) -> Self {
        self.member_id = Some(value.into());
        self
    }

    pub fn account_id(mut self, value: impl Into<String>) -> Self {
        self.account_id = Some(value.into());
        self
    }

    pub fn created_before(mut self, value: DateTime<FixedOffset>) -> Self {
        self.created_before = Some(value);
        self
    }

    pub fn created_after(mut self, value: DateTime<FixedOffset>) -> Self {
        self.created_after = Some(value);
        self
    }

    pub fn future_usage(mut self, value: ListPaymentMethodsRequestFutureUsage) -> Self {
        self.future_usage = Some(value);
        self
    }

    pub fn payment_method_types(mut self, value: Vec<Option<PaymentMethodTypes>>) -> Self {
        self.payment_method_types = Some(value);
        self
    }

    pub fn card_brands(mut self, value: Vec<Option<CardBrands>>) -> Self {
        self.card_brands = Some(value);
        self
    }

    pub fn card_funding_types(mut self, value: Vec<Option<CardFundingTypes>>) -> Self {
        self.card_funding_types = Some(value);
        self
    }

    pub fn has_payer_document(mut self, value: bool) -> Self {
        self.has_payer_document = Some(value);
        self
    }

    pub fn billing_address_level(
        mut self,
        value: ListPaymentMethodsRequestBillingAddressLevel,
    ) -> Self {
        self.billing_address_level = Some(value);
        self
    }

    pub fn expired(mut self, value: bool) -> Self {
        self.expired = Some(value);
        self
    }

    pub fn broken(mut self, value: bool) -> Self {
        self.broken = Some(value);
        self
    }

    pub fn order(mut self, value: ListPaymentMethodsRequestOrder) -> Self {
        self.order = Some(value);
        self
    }

    pub fn direction(mut self, value: ListPaymentMethodsRequestDirection) -> Self {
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

    /// Consumes the builder and constructs a [`PaymentMethodsListQueryRequest`].
    /// This method will fail if any of the following fields are not set:
    /// - [`payment_method_types`](PaymentMethodsListQueryRequestBuilder::payment_method_types)
    /// - [`card_brands`](PaymentMethodsListQueryRequestBuilder::card_brands)
    /// - [`card_funding_types`](PaymentMethodsListQueryRequestBuilder::card_funding_types)
    pub fn build(self) -> Result<PaymentMethodsListQueryRequest, BuildError> {
        Ok(PaymentMethodsListQueryRequest {
            member_id: self.member_id,
            account_id: self.account_id,
            created_before: self.created_before,
            created_after: self.created_after,
            future_usage: self.future_usage,
            payment_method_types: self
                .payment_method_types
                .ok_or_else(|| BuildError::missing_field("payment_method_types"))?,
            card_brands: self
                .card_brands
                .ok_or_else(|| BuildError::missing_field("card_brands"))?,
            card_funding_types: self
                .card_funding_types
                .ok_or_else(|| BuildError::missing_field("card_funding_types"))?,
            has_payer_document: self.has_payer_document,
            billing_address_level: self.billing_address_level,
            expired: self.expired,
            broken: self.broken,
            order: self.order,
            direction: self.direction,
            first: self.first,
            after: self.after,
            last: self.last,
            before: self.before,
        })
    }
}
