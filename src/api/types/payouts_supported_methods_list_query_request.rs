pub use crate::prelude::*;

/// Query parameters for list
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct PayoutsSupportedMethodsListQueryRequest {
    /// The owning account ID (a biz_ identifier). Provide this or user_id.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub account_id: Option<String>,
    /// The owning user ID (a user_ identifier). Provide this or account_id.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub user_id: Option<String>,
    /// ISO 3166-1 alpha-2 country code for the bank account or wallet, such as `US`. Defaults to the country of supported_payout_method_id when one is given, otherwise the payout account's country.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub country: Option<String>,
    /// Optional payout amount in whole currency units, for example `250.00`. When provided, each destination includes per-currency fee and delivery quotes.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers::option")]
    pub amount: Option<f64>,
    /// Currency code of the amount, for example `usd`. Only meaningful with amount.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub currency: Option<String>,
    /// Narrows the list to one supported payout method (a podst_ identifier) and includes the required_fields needed to save it as a payout method.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub supported_payout_method_id: Option<String>,
    /// Currency the supported payout method would deliver payouts in. Only meaningful with supported_payout_method_id; required fields vary by destination currency.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub destination_currency: Option<String>,
    /// Who will own the payout method. `first_party` is the account itself. `third_party` is a recipient the account pays, saved with `recipient` on `POST /payouts/methods`, which needs no identity fields. Only meaningful with supported_payout_method_id.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub party_type: Option<ListSupportedMethodsRequestPartyType>,
    /// Whether to list each bank as its own payout method in countries where people choose a bank by name. Each bank has `parent_id` set to the bank deposit method that lists it. When `false`, these countries list one bank deposit method instead.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub include_individual_banks: Option<bool>,
    /// In countries that list methods by payout route, only list one generic method per route and receiving currency. Each is the method that costs least for the amount, and has `category` and `rail` set. Returns an empty list there when no generic method is available. Other countries list as without this parameter.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub generic_only: Option<bool>,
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

impl PayoutsSupportedMethodsListQueryRequest {
    pub fn builder() -> PayoutsSupportedMethodsListQueryRequestBuilder {
        <PayoutsSupportedMethodsListQueryRequestBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct PayoutsSupportedMethodsListQueryRequestBuilder {
    account_id: Option<String>,
    user_id: Option<String>,
    country: Option<String>,
    amount: Option<f64>,
    currency: Option<String>,
    supported_payout_method_id: Option<String>,
    destination_currency: Option<String>,
    party_type: Option<ListSupportedMethodsRequestPartyType>,
    include_individual_banks: Option<bool>,
    generic_only: Option<bool>,
    first: Option<i64>,
    after: Option<String>,
    last: Option<i64>,
    before: Option<String>,
}

impl PayoutsSupportedMethodsListQueryRequestBuilder {
    pub fn account_id(mut self, value: impl Into<String>) -> Self {
        self.account_id = Some(value.into());
        self
    }

    pub fn user_id(mut self, value: impl Into<String>) -> Self {
        self.user_id = Some(value.into());
        self
    }

    pub fn country(mut self, value: impl Into<String>) -> Self {
        self.country = Some(value.into());
        self
    }

    pub fn amount(mut self, value: f64) -> Self {
        self.amount = Some(value);
        self
    }

    pub fn currency(mut self, value: impl Into<String>) -> Self {
        self.currency = Some(value.into());
        self
    }

    pub fn supported_payout_method_id(mut self, value: impl Into<String>) -> Self {
        self.supported_payout_method_id = Some(value.into());
        self
    }

    pub fn destination_currency(mut self, value: impl Into<String>) -> Self {
        self.destination_currency = Some(value.into());
        self
    }

    pub fn party_type(mut self, value: ListSupportedMethodsRequestPartyType) -> Self {
        self.party_type = Some(value);
        self
    }

    pub fn include_individual_banks(mut self, value: bool) -> Self {
        self.include_individual_banks = Some(value);
        self
    }

    pub fn generic_only(mut self, value: bool) -> Self {
        self.generic_only = Some(value);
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

    /// Consumes the builder and constructs a [`PayoutsSupportedMethodsListQueryRequest`].
    pub fn build(self) -> Result<PayoutsSupportedMethodsListQueryRequest, BuildError> {
        Ok(PayoutsSupportedMethodsListQueryRequest {
            account_id: self.account_id,
            user_id: self.user_id,
            country: self.country,
            amount: self.amount,
            currency: self.currency,
            supported_payout_method_id: self.supported_payout_method_id,
            destination_currency: self.destination_currency,
            party_type: self.party_type,
            include_individual_banks: self.include_individual_banks,
            generic_only: self.generic_only,
            first: self.first,
            after: self.after,
            last: self.last,
            before: self.before,
        })
    }
}
