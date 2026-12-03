pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct CreateDirectPaymentRequest {
    /// The code an affiliate link carries, which is the affiliate's username. The affiliate is credited for this payment as on a checkout session. A code naming no one eligible to earn on the product is ignored, and the payment goes ahead. A promo code with its own affiliate takes precedence. No affiliate is credited on a variant without a product or on a purchase of several variants. At most 255 characters.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub affiliate_code: Option<String>,
    /// Minutes after authorization at which Whop captures the hold automatically unless it has been voided. Requires `capture: false`. Between 5 and 5760 (4 days).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub auto_capture_after_minutes: Option<i64>,
    /// The buyer's billing details.
    #[serde(default)]
    pub billing_details: CreateDirectRequestBillingDetails,
    /// Whether to capture the payment immediately. Defaults to true. Pass false to place an authorization hold that must be captured in full within five days via the capture endpoint, or automatically after `auto_capture_after_minutes`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub capture: Option<bool>,
    /// What the buyer is purchasing. Each entry names an existing variant by `variant_id`. Several entries form a cart, which requires every variant to be compatible, belong to this account, and use the same currency.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub line_items: Option<Vec<CreateDirectRequestLineItemsItem>>,
    /// The member to charge, prefixed `mber_`. When omitted the buyer is resolved from `billing_details.email`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub member_id: Option<String>,
    /// Custom metadata to attach to the payment.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub metadata: Option<HashMap<String, Option<String>>>,
    /// Whether the charge is merchant-initiated, with the buyer not present. Defaults to false. When true, `payment_method.card.network_transaction_id` is required: a merchant-initiated charge on a card Whop has not charged before carries the id of the card's prior customer-initiated transaction. No 3D Secure step is offered: an issuer that requires the buyer to authenticate declines the charge, and the payment fails with that reason so the card can be charged again with the buyer present. A declined card is not saved.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub off_session: Option<bool>,
    /// The payment method to charge, as the raw details the caller holds. Raw details are accepted only on the vault host, where Whop's vault tokenizes them in transit; the official SDKs route this operation there. Whop's own clients, which tokenize with the Basis Theory SDK, send the resulting token intent id to the regular host.
    pub payment_method: CreateDirectRequestPaymentMethod,
    /// Deprecated: send `variant`, which takes `billing_type` in place of `plan_type`. Accepted only from callers pinned to an API version before 2026-10-27-2.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub plan: Option<CreateDirectRequestPlan>,
    /// Deprecated: send `variant_id`. Accepted only from callers pinned to an API version before 2026-10-27-2.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub plan_id: Option<String>,
    /// A payment quote from `POST /payment_quotes`, prefixed `pq_`. The payment charges exactly the quote: its purchase (its variants and quantities, or the `variant` it priced), which this body may then omit, its promo code, and its tax, the quote's `tax_amount` rather than a figure calculated now. Omit it, or send null, to have tax calculated when the payment is charged. The quote must belong to `account_id`. A purchase field you omit or send as null takes the quote's value; the buyer's email, the addresses and the payment method are this request's own, never the quote's. Whatever you do send must describe the quoted purchase: the same variants, quantities and promo code. A quote that priced `variant` takes only the same `variant` you sent to `POST /payment_quotes` (or omit the purchase to take the quoted one), never `variant_id` or `line_items`, and a quote that priced variants by id never takes `variant`. Unless the quote located no buyer (`located_by` is null), the address the payment carries (its shipping address, else its billing address) must put the buyer where the quote priced tax, by country, state and postal code; otherwise the payment is refused with 400 before the payment method is used. A quote located by IP address or by the country the buyer chose (`located_by` is `ip_address` or `presentment_country`) is a preview and cannot be paid. A `card_present` payment takes only a quote priced with a `card_present` `payment_method`, and its `discount` and `line_items[].discount` must be the ones the quote priced. Any other payment refuses such a quote. A quote is consumed by one payment: a declined payment keeps it and can be retried; a new payment needs a new quote. A quote cannot be charged by a processor that doesn't take quotes, such as a seller's own connected PayPal account; such a payment is refused before the payment method is used. A quote priced in a `presentment_currency` is charged in that currency at the quote's `exchange_rate`. A payment refused over its quote carries an error `code`. `quote_expired`: the quote has expired; quote again. `quote_tax_unavailable`: the quote could not price tax; quote again, or omit `quote_id`. `quote_preview_only`: the quote was located by IP address or by the country the buyer chose; quote again with the buyer's address. `quote_in_use` (409): another payment holds the quote. `quote_mismatch`: the purchase or the buyer's address is not the one quoted. `quote_rate_expired`: the exchange rate the quote was priced at has moved too far to charge; quote again. `payment_method_currency_unsupported`: the payment method cannot pay in the quote's currency; use another method, or quote again in another currency. `quote_processor_unsupported`: the payment would be processed by a processor that doesn't take quotes, such as a seller's own connected PayPal account; use another method, or omit `quote_id` to have tax calculated when the payment is charged.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub quote_id: Option<String>,
    /// Where the buyer continues after completing an off-site step such as 3D Secure. An absolute https URL without credentials, at most 2,048 characters.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub return_url: Option<String>,
    /// Attests that the buyer was told the card will be saved for later charges. `off_session` for merchant-initiated charges, `on_session` for buyer-present ones.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub setup_future_usage: Option<CreateDirectRequestSetupFutureUsage>,
    /// Overrides the text on the buyer's card statement for this payment only. Must start with `WHOP*`, be 5-22 characters, contain at least one letter, and use only Latin letters, numbers, spaces, underscores, hyphens, or asterisks.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub statement_descriptor: Option<String>,
    /// The account the purchase belongs to, prefixed `biz_`.
    #[serde(default)]
    pub account_id: String,
    /// The promo code as the buyer typed it, matched within the account regardless of case and surrounding spaces, as checkout matches it. It must be valid for the variant. Send it or `promo_code_id`, not both; an empty or whitespace-only string counts as not sent. A code the account does not have, or one that is no longer active, is refused before anything is written, with the error code `promo_invalid`. A code this purchase cannot use, such as one with no uses left or one restricted to other variants, products or buyers, is refused with `promo_invalid` too, and the error's message says why.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub promo_code: Option<String>,
    /// An active promo code to apply, prefixed `promo_`. It must belong to the account and be valid for the variant. Send it or `promo_code`, not both. A code this purchase cannot use is refused with the error code `promo_invalid`, and the error's message says why.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub promo_code_id: Option<String>,
    /// The variant purchased, described by its attributes instead of an id: the variant with exactly these attributes is used, and one is created when none exists. Mutually exclusive with `variant_id` and `line_items`. Creating a variant requires `plan:create`; creating or updating a product requires the corresponding product permission.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub variant: Option<PaymentInputVariant>,
    /// The variant purchased, prefixed `plan_`. It must belong to the account. Mutually exclusive with `variant` and `line_items`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub variant_id: Option<String>,
}

impl CreateDirectPaymentRequest {
    pub fn builder() -> CreateDirectPaymentRequestBuilder {
        <CreateDirectPaymentRequestBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct CreateDirectPaymentRequestBuilder {
    affiliate_code: Option<String>,
    auto_capture_after_minutes: Option<i64>,
    billing_details: Option<CreateDirectRequestBillingDetails>,
    capture: Option<bool>,
    line_items: Option<Vec<CreateDirectRequestLineItemsItem>>,
    member_id: Option<String>,
    metadata: Option<HashMap<String, Option<String>>>,
    off_session: Option<bool>,
    payment_method: Option<CreateDirectRequestPaymentMethod>,
    plan: Option<CreateDirectRequestPlan>,
    plan_id: Option<String>,
    quote_id: Option<String>,
    return_url: Option<String>,
    setup_future_usage: Option<CreateDirectRequestSetupFutureUsage>,
    statement_descriptor: Option<String>,
    account_id: Option<String>,
    promo_code: Option<String>,
    promo_code_id: Option<String>,
    variant: Option<PaymentInputVariant>,
    variant_id: Option<String>,
}

impl CreateDirectPaymentRequestBuilder {
    pub fn affiliate_code(mut self, value: impl Into<String>) -> Self {
        self.affiliate_code = Some(value.into());
        self
    }

    pub fn auto_capture_after_minutes(mut self, value: i64) -> Self {
        self.auto_capture_after_minutes = Some(value);
        self
    }

    pub fn billing_details(mut self, value: CreateDirectRequestBillingDetails) -> Self {
        self.billing_details = Some(value);
        self
    }

    pub fn capture(mut self, value: bool) -> Self {
        self.capture = Some(value);
        self
    }

    pub fn line_items(mut self, value: Vec<CreateDirectRequestLineItemsItem>) -> Self {
        self.line_items = Some(value);
        self
    }

    pub fn member_id(mut self, value: impl Into<String>) -> Self {
        self.member_id = Some(value.into());
        self
    }

    pub fn metadata(mut self, value: HashMap<String, Option<String>>) -> Self {
        self.metadata = Some(value);
        self
    }

    pub fn off_session(mut self, value: bool) -> Self {
        self.off_session = Some(value);
        self
    }

    pub fn payment_method(mut self, value: CreateDirectRequestPaymentMethod) -> Self {
        self.payment_method = Some(value);
        self
    }

    pub fn plan(mut self, value: CreateDirectRequestPlan) -> Self {
        self.plan = Some(value);
        self
    }

    pub fn plan_id(mut self, value: impl Into<String>) -> Self {
        self.plan_id = Some(value.into());
        self
    }

    pub fn quote_id(mut self, value: impl Into<String>) -> Self {
        self.quote_id = Some(value.into());
        self
    }

    pub fn return_url(mut self, value: impl Into<String>) -> Self {
        self.return_url = Some(value.into());
        self
    }

    pub fn setup_future_usage(mut self, value: CreateDirectRequestSetupFutureUsage) -> Self {
        self.setup_future_usage = Some(value);
        self
    }

    pub fn statement_descriptor(mut self, value: impl Into<String>) -> Self {
        self.statement_descriptor = Some(value.into());
        self
    }

    pub fn account_id(mut self, value: impl Into<String>) -> Self {
        self.account_id = Some(value.into());
        self
    }

    pub fn promo_code(mut self, value: impl Into<String>) -> Self {
        self.promo_code = Some(value.into());
        self
    }

    pub fn promo_code_id(mut self, value: impl Into<String>) -> Self {
        self.promo_code_id = Some(value.into());
        self
    }

    pub fn variant(mut self, value: PaymentInputVariant) -> Self {
        self.variant = Some(value);
        self
    }

    pub fn variant_id(mut self, value: impl Into<String>) -> Self {
        self.variant_id = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`CreateDirectPaymentRequest`].
    /// This method will fail if any of the following fields are not set:
    /// - [`billing_details`](CreateDirectPaymentRequestBuilder::billing_details)
    /// - [`payment_method`](CreateDirectPaymentRequestBuilder::payment_method)
    /// - [`account_id`](CreateDirectPaymentRequestBuilder::account_id)
    pub fn build(self) -> Result<CreateDirectPaymentRequest, BuildError> {
        Ok(CreateDirectPaymentRequest {
            affiliate_code: self.affiliate_code,
            auto_capture_after_minutes: self.auto_capture_after_minutes,
            billing_details: self
                .billing_details
                .ok_or_else(|| BuildError::missing_field("billing_details"))?,
            capture: self.capture,
            line_items: self.line_items,
            member_id: self.member_id,
            metadata: self.metadata,
            off_session: self.off_session,
            payment_method: self
                .payment_method
                .ok_or_else(|| BuildError::missing_field("payment_method"))?,
            plan: self.plan,
            plan_id: self.plan_id,
            quote_id: self.quote_id,
            return_url: self.return_url,
            setup_future_usage: self.setup_future_usage,
            statement_descriptor: self.statement_descriptor,
            account_id: self
                .account_id
                .ok_or_else(|| BuildError::missing_field("account_id"))?,
            promo_code: self.promo_code,
            promo_code_id: self.promo_code_id,
            variant: self.variant,
            variant_id: self.variant_id,
        })
    }
}
