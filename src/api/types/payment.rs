pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct Payment {
    /// The account that received the payment, prefixed `biz_`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub account_id: Option<String>,
    /// What the account keeps: the total less Whop's fees. Null when you read the payment as its buyer.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub amount_after_fees: Option<Money>,
    /// What the buyer is charged for this payment: the total plus any buyer fees, in the currency the buyer pays in. Refunds do not reduce it; `presentment_refunded_amount` states them in the same currency.
    #[serde(default)]
    pub amount_charged: Money,
    /// When Whop will capture this authorized card payment automatically unless it is voided first, as an ISO 8601 timestamp. Null when no automatic capture was requested.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub auto_capture_at: Option<String>,
    /// True when Whop refunded the payment automatically, for example on a dispute alert.
    #[serde(default)]
    pub auto_refunded: bool,
    /// The billing address the buyer entered, or null.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub billing_address: Option<PaymentAddress>,
    /// Why the charge was created: a first purchase, a renewal, a one-time payment, or a manual charge. `add_on` is a one-time charge to add items to a membership. `variant_change` is a proration charge to change its variant.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub billing_reason: Option<BillingReasons>,
    /// When the hold on this authorized card payment expires if it is not captured first, as an ISO 8601 timestamp. Null when the payment was not created for later capture.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub capture_expires_at: Option<String>,
    /// The checkout configuration the buyer paid through, prefixed `ch_`, or null.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub checkout_configuration_id: Option<String>,
    /// The scheme and host of the website where the buyer opened the checkout, such as `https://store.example.com`. Use it to tell apart payments from different websites on one account. Null when the website was not recorded, including for payments made without the buyer present.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub checkout_origin: Option<String>,
    /// The checkout session the buyer paid through, prefixed `chs_`. The `checkout_started` event for that session ends its `id` with this ID. Null when the payment did not come from a checkout session, such as a renewal.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub checkout_session_id: Option<String>,
    /// The checkout experience that produced this payment, such as `embedded_checkout` for a checkout on the account's own website or `off_session` for a subscription renewal. Null when the checkout was not recorded.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub checkout_surface: Option<PaymentCheckoutSurface>,
    /// The credential a buyer's surface presents to poll this payment, set its return URL and resume it when the bank asked the customer to authenticate. Only on payments created from a confirmation token or waiting on that authentication, null when you read the payment as its buyer, and always null in list responses — retrieve the payment for it.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub client_secret: Option<String>,
    /// When the payment was created, as an ISO 8601 timestamp.
    #[serde(default)]
    pub created_at: String,
    /// The currency the payment settles in, lowercase ISO 4217. Every money field below is stated in it unless it says otherwise.
    pub currency: Currencies,
    /// The buyer's email address. Null without `member:email:read` on the account or when the buyer has no assigned email.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub customer_email: Option<String>,
    /// The phone number the buyer gave at checkout, when one was collected.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub customer_phone: Option<String>,
    /// The normalized decline reason of the most recent failed attempt, or null.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub decline_code: Option<PaymentDeclineCodes>,
    /// When an issuer warned that this payment will be disputed, or null.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub dispute_alerted_at: Option<String>,
    /// When the most recent dispute on this payment was opened, as an ISO 8601 timestamp. Null when the payment was never disputed, or without the payment:dispute:read permission.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub dispute_created_at: Option<String>,
    /// Why the most recent attempt failed, in plain words, or null.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub failure_message: Option<String>,
    /// For installment methods, how many payments the charge splits into.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers::option")]
    pub financing_installments_count: Option<f64>,
    /// For financing methods, the most the buyer qualified to borrow from the lender. It is the latest amount the lender reported, so it can change. It can be more or less than `total`. Null when the lender reported no amount, or when you read the payment as its buyer.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub financing_max_qualified_amount: Option<Money>,
    #[serde(default)]
    pub holds: Vec<PaymentHold>,
    /// Payment ID, prefixed `pay_`.
    #[serde(default)]
    pub id: String,
    /// True when the Whop Dispute Insurance Program covers fraud disputes on this payment. False when the account is in the program but this payment is not covered. Null when the account is not in the program, and when you read the payment as its buyer.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub insured: Option<bool>,
    /// IP address that Whop captured from the buyer's browser at checkout. Null when the buyer was not present at checkout, for example a subscription renewal or a charge made without the buyer. Also null when you read the payment as its buyer.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ip_address: Option<String>,
    /// When the most recent charge attempt ran, or null.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub last_payment_attempt_at: Option<String>,
    #[serde(default)]
    pub line_items: Vec<ReceiptLineItem>,
    /// The buyer's member record on the account, prefixed `mber_`. Null without the member:basic:read permission, unless you are the buyer.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub member_id: Option<String>,
    /// The membership this payment is billed against, prefixed `mem_`. Null for one-off purchases, or without the member:basic:read permission unless you are the buyer.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub membership_id: Option<String>,
    /// Your own key-value data on the payment, as it is now. You set it when you create the payment and change it with Update Payment. Null when you read the payment as its buyer.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub metadata: Option<HashMap<String, serde_json::Value>>,
    /// True for a paid payment with a shipping address, no shipment, and no full refund. Null without the shipment:basic:read permission.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub missing_tracking: Option<bool>,
    /// True when funds are held until the order ships and no tracking number has been added yet. Null without the shipment:basic:read permission.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub needs_tracking: Option<bool>,
    /// When the next automatic retry is scheduled, or null.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub next_payment_attempt_at: Option<String>,
    /// When the money was collected, or null while it has not been.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub paid_at: Option<String>,
    /// The instrument shaped for display: a buyer-facing name, the standard icon set, and when it was a card, the card's brand, last four, issuer identification number, and the network transaction id the account uses for the card. The network transaction id is null when you read the payment as its buyer.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub payment_instrument: Option<PaymentInstrument>,
    /// Card facts for the payment method and the charge's 3D Secure result. Included when you retrieve the payment. Omitted when you read the payment as its buyer. Omitted from list responses.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub payment_method_details: Option<PaymentPaymentMethodDetails>,
    /// The stored payment method that was charged, prefixed `payt_`. Null when the method was not saved.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub payment_method_id: Option<String>,
    /// The kind of instrument used, for example `card`, `apple_pay`, `klarna`, or `us_bank_account`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub payment_method_type: Option<PaymentMethodTypes>,
    #[serde(default)]
    pub payment_rule_matches: Vec<PaymentRuleMatch>,
    /// How many charge attempts have failed on this payment.
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers")]
    pub payments_failed: f64,
    /// How much has been refunded so far, in the currency presented to the buyer. Zero when nothing has been refunded.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub presentment_refunded_amount: Option<Money>,
    /// The account-facing total in the currency presented to the buyer, before conversion into the settlement currency. Excludes buyer fees.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub presentment_total: Option<Money>,
    /// The product the variant belongs to, prefixed `prod_`. Null for a variant with no product.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub product_id: Option<String>,
    /// The promo code applied at checkout, prefixed `promo_`, or null.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub promo_code_id: Option<String>,
    /// The payment quote this payment charged, prefixed `pq_`: its purchase, promo code and `tax.amount` are the quote's. Null when the payment named no quote and tax was calculated at charge time.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub quote_id: Option<String>,
    /// Whop-hosted URL where the buyer can sign in and complete 3D Secure for an off-session charge the bank challenged — a subscription renewal or a saved-card payment. Null when recovery is unavailable, you lack `member:basic:read`, or in list responses. Retrieve the payment for it.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub recovery_url: Option<String>,
    /// True when the payment is `paid`, not yet fully refunded, and its processor supports refunds.
    #[serde(default)]
    pub refundable: bool,
    /// How much has been refunded so far, as it settled — refunds convert at the rate in force when each one was issued, not the payment's original rate.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub refunded_amount: Option<Money>,
    /// When the payment was refunded, or null.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub refunded_at: Option<String>,
    /// Why the buyer cannot open a Resolution Center case on this payment with `POST /resolution_center_cases`, or null when they can. `already_opened`: a case is already open or was decided (a withdrawn case does not count). `unsupported_payment_processor`: the payment method does not support cases. `out_of_date`: the window to open a case has passed. `not_paid`: the payment is not `paid`. `free`: nothing was charged. `already_refunded`: some of it has been refunded.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub resolution_center_ineligible_reason: Option<PaymentResolutionCenterIneligibleReason>,
    /// When the earliest response is due on a dispute or Resolution Center case awaiting the account's response, as an ISO 8601 timestamp. Null when nothing awaits a response, or without the permission to read that dispute or case.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub response_due_at: Option<String>,
    /// True when the payment can be retried by hand with `POST /payments/{id}/retry`. The payment must be `open` and not paid through an invoice payment link. Its membership must be `active`, `trialing`, or `past_due`, or the payment must be a failed first payment on a `drafted` membership. Its one manual retry must not be used up. A retry can still be refused when the account cannot currently accept payments.
    #[serde(default)]
    pub retryable: bool,
    /// This payment's customer and location risk facts for the account. Included when you retrieve the payment. Omitted when you read the payment as its buyer. Omitted from list responses.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub risk_analysis: Option<PaymentRiskAnalysis>,
    /// Whop's published risk index from 0 (lowest) to 100 (highest), including enforced decision floors. This is not a fraud probability. Null when no score is available or you read the payment as its buyer.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers::option")]
    pub risk_score: Option<f64>,
    /// Deprecated. Risk score explanations are no longer provided; always null.
    /// DEPRECATED: Risk score explanations are no longer provided. Always null.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub risk_signals: Option<HashMap<String, serde_json::Value>>,
    /// When the portion not listed in `holds` posts to the account's available balance, at midnight UTC. The `financial_activity.funds_available` webhook's `posted_at` carries the same value when the settlement that clears it posts. Null until the payment is paid or when you read the payment as its buyer, and always null in list responses — retrieve the payment for it.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub settlement_time_at: Option<String>,
    /// The shipment fulfilling this payment, prefixed `ship_`. Null when nothing ships or without the shipment:basic:read permission.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub shipment_id: Option<String>,
    /// The shipping address for physical goods, or null.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub shipping_address: Option<PaymentAddress>,
    /// The text the buyer's bank or card statement shows for this payment. Null when the processor did not report one.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub statement_descriptor: Option<String>,
    /// The lifecycle state of the charge: `open` while collection is outstanding, `paid` once the money moved, `pending` while a settlement rail clears, `void`/`uncollectible` when it ended without collecting.
    pub status: ReceiptStatus,
    /// The dashboard's finer-grained reading of the payment, folding in refunds, disputes and Resolution Center cases.
    pub substatus: FriendlyReceiptStatus,
    /// The price before discounts, tax and fees.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub subtotal: Option<Money>,
    /// The card surcharge the buyer pays for paying by credit card. It is included in `total` and `amount_charged`, and appears in `line_items` as a line of its own. Null when the payment has no surcharge.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub surcharge: Option<Money>,
    /// Tax details for the payment, including collected amounts, refunded tax, behavior, and jurisdiction breakdown.
    #[serde(default)]
    pub tax: PaymentTax,
    /// True when the buyer completed 3D Secure for this payment.
    #[serde(default)]
    pub three_ds_verified: bool,
    /// The account-facing total: the price after discounts, plus any tax added on top. Excludes buyer fees, which the buyer pays above this amount — so this is not necessarily what the buyer's statement shows; `amount_charged` is what the buyer is charged.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub total: Option<Money>,
    /// When the payment last changed, as an ISO 8601 timestamp.
    #[serde(default)]
    pub updated_at: String,
    /// The total converted to USD at the time of the charge, for reporting across currencies. Excludes the adaptive pricing FX markup, which the account does not keep. Null when you read the payment as its buyer.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub usd_total: Option<Money>,
    /// The buyer. Null when the buyer is an account rather than a user.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub user: Option<UserSummary>,
    /// The buyer's browser user agent at checkout. Null when the buyer was not present at checkout, such as a subscription renewal, or without the member:basic:read permission.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub user_agent: Option<String>,
    /// The variant that was charged, prefixed `plan_`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub variant_id: Option<String>,
    /// The Address Verification Service (AVS), cardholder name, and Card Verification Value (CVV/CVC) results, or null when the processor returned none or you read the payment as its buyer.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub verification_checks: Option<PaymentVerificationChecks>,
    /// True when the payment can be voided or canceled. The request is rejected if the payment is no longer eligible — see `POST /payments/{id}/void`.
    #[serde(default)]
    pub voidable: bool,
    /// The Whop pixel's visitor ID for the buyer's browser at checkout, prefixed `wuid_`. Null when the checkout page had no Whop pixel, when the buyer was not present at checkout, or without the member:basic:read permission.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub wuid: Option<String>,
}

impl Payment {
    pub fn builder() -> PaymentBuilder {
        <PaymentBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct PaymentBuilder {
    account_id: Option<String>,
    amount_after_fees: Option<Money>,
    amount_charged: Option<Money>,
    auto_capture_at: Option<String>,
    auto_refunded: Option<bool>,
    billing_address: Option<PaymentAddress>,
    billing_reason: Option<BillingReasons>,
    capture_expires_at: Option<String>,
    checkout_configuration_id: Option<String>,
    checkout_origin: Option<String>,
    checkout_session_id: Option<String>,
    checkout_surface: Option<PaymentCheckoutSurface>,
    client_secret: Option<String>,
    created_at: Option<String>,
    currency: Option<Currencies>,
    customer_email: Option<String>,
    customer_phone: Option<String>,
    decline_code: Option<PaymentDeclineCodes>,
    dispute_alerted_at: Option<String>,
    dispute_created_at: Option<String>,
    failure_message: Option<String>,
    financing_installments_count: Option<f64>,
    financing_max_qualified_amount: Option<Money>,
    holds: Option<Vec<PaymentHold>>,
    id: Option<String>,
    insured: Option<bool>,
    ip_address: Option<String>,
    last_payment_attempt_at: Option<String>,
    line_items: Option<Vec<ReceiptLineItem>>,
    member_id: Option<String>,
    membership_id: Option<String>,
    metadata: Option<HashMap<String, serde_json::Value>>,
    missing_tracking: Option<bool>,
    needs_tracking: Option<bool>,
    next_payment_attempt_at: Option<String>,
    paid_at: Option<String>,
    payment_instrument: Option<PaymentInstrument>,
    payment_method_details: Option<PaymentPaymentMethodDetails>,
    payment_method_id: Option<String>,
    payment_method_type: Option<PaymentMethodTypes>,
    payment_rule_matches: Option<Vec<PaymentRuleMatch>>,
    payments_failed: Option<f64>,
    presentment_refunded_amount: Option<Money>,
    presentment_total: Option<Money>,
    product_id: Option<String>,
    promo_code_id: Option<String>,
    quote_id: Option<String>,
    recovery_url: Option<String>,
    refundable: Option<bool>,
    refunded_amount: Option<Money>,
    refunded_at: Option<String>,
    resolution_center_ineligible_reason: Option<PaymentResolutionCenterIneligibleReason>,
    response_due_at: Option<String>,
    retryable: Option<bool>,
    risk_analysis: Option<PaymentRiskAnalysis>,
    risk_score: Option<f64>,
    risk_signals: Option<HashMap<String, serde_json::Value>>,
    settlement_time_at: Option<String>,
    shipment_id: Option<String>,
    shipping_address: Option<PaymentAddress>,
    statement_descriptor: Option<String>,
    status: Option<ReceiptStatus>,
    substatus: Option<FriendlyReceiptStatus>,
    subtotal: Option<Money>,
    surcharge: Option<Money>,
    tax: Option<PaymentTax>,
    three_ds_verified: Option<bool>,
    total: Option<Money>,
    updated_at: Option<String>,
    usd_total: Option<Money>,
    user: Option<UserSummary>,
    user_agent: Option<String>,
    variant_id: Option<String>,
    verification_checks: Option<PaymentVerificationChecks>,
    voidable: Option<bool>,
    wuid: Option<String>,
}

impl PaymentBuilder {
    pub fn account_id(mut self, value: impl Into<String>) -> Self {
        self.account_id = Some(value.into());
        self
    }

    pub fn amount_after_fees(mut self, value: Money) -> Self {
        self.amount_after_fees = Some(value);
        self
    }

    pub fn amount_charged(mut self, value: Money) -> Self {
        self.amount_charged = Some(value);
        self
    }

    pub fn auto_capture_at(mut self, value: impl Into<String>) -> Self {
        self.auto_capture_at = Some(value.into());
        self
    }

    pub fn auto_refunded(mut self, value: bool) -> Self {
        self.auto_refunded = Some(value);
        self
    }

    pub fn billing_address(mut self, value: PaymentAddress) -> Self {
        self.billing_address = Some(value);
        self
    }

    pub fn billing_reason(mut self, value: BillingReasons) -> Self {
        self.billing_reason = Some(value);
        self
    }

    pub fn capture_expires_at(mut self, value: impl Into<String>) -> Self {
        self.capture_expires_at = Some(value.into());
        self
    }

    pub fn checkout_configuration_id(mut self, value: impl Into<String>) -> Self {
        self.checkout_configuration_id = Some(value.into());
        self
    }

    pub fn checkout_origin(mut self, value: impl Into<String>) -> Self {
        self.checkout_origin = Some(value.into());
        self
    }

    pub fn checkout_session_id(mut self, value: impl Into<String>) -> Self {
        self.checkout_session_id = Some(value.into());
        self
    }

    pub fn checkout_surface(mut self, value: PaymentCheckoutSurface) -> Self {
        self.checkout_surface = Some(value);
        self
    }

    pub fn client_secret(mut self, value: impl Into<String>) -> Self {
        self.client_secret = Some(value.into());
        self
    }

    pub fn created_at(mut self, value: impl Into<String>) -> Self {
        self.created_at = Some(value.into());
        self
    }

    pub fn currency(mut self, value: Currencies) -> Self {
        self.currency = Some(value);
        self
    }

    pub fn customer_email(mut self, value: impl Into<String>) -> Self {
        self.customer_email = Some(value.into());
        self
    }

    pub fn customer_phone(mut self, value: impl Into<String>) -> Self {
        self.customer_phone = Some(value.into());
        self
    }

    pub fn decline_code(mut self, value: PaymentDeclineCodes) -> Self {
        self.decline_code = Some(value);
        self
    }

    pub fn dispute_alerted_at(mut self, value: impl Into<String>) -> Self {
        self.dispute_alerted_at = Some(value.into());
        self
    }

    pub fn dispute_created_at(mut self, value: impl Into<String>) -> Self {
        self.dispute_created_at = Some(value.into());
        self
    }

    pub fn failure_message(mut self, value: impl Into<String>) -> Self {
        self.failure_message = Some(value.into());
        self
    }

    pub fn financing_installments_count(mut self, value: f64) -> Self {
        self.financing_installments_count = Some(value);
        self
    }

    pub fn financing_max_qualified_amount(mut self, value: Money) -> Self {
        self.financing_max_qualified_amount = Some(value);
        self
    }

    pub fn holds(mut self, value: Vec<PaymentHold>) -> Self {
        self.holds = Some(value);
        self
    }

    pub fn id(mut self, value: impl Into<String>) -> Self {
        self.id = Some(value.into());
        self
    }

    pub fn insured(mut self, value: bool) -> Self {
        self.insured = Some(value);
        self
    }

    pub fn ip_address(mut self, value: impl Into<String>) -> Self {
        self.ip_address = Some(value.into());
        self
    }

    pub fn last_payment_attempt_at(mut self, value: impl Into<String>) -> Self {
        self.last_payment_attempt_at = Some(value.into());
        self
    }

    pub fn line_items(mut self, value: Vec<ReceiptLineItem>) -> Self {
        self.line_items = Some(value);
        self
    }

    pub fn member_id(mut self, value: impl Into<String>) -> Self {
        self.member_id = Some(value.into());
        self
    }

    pub fn membership_id(mut self, value: impl Into<String>) -> Self {
        self.membership_id = Some(value.into());
        self
    }

    pub fn metadata(mut self, value: HashMap<String, serde_json::Value>) -> Self {
        self.metadata = Some(value);
        self
    }

    pub fn missing_tracking(mut self, value: bool) -> Self {
        self.missing_tracking = Some(value);
        self
    }

    pub fn needs_tracking(mut self, value: bool) -> Self {
        self.needs_tracking = Some(value);
        self
    }

    pub fn next_payment_attempt_at(mut self, value: impl Into<String>) -> Self {
        self.next_payment_attempt_at = Some(value.into());
        self
    }

    pub fn paid_at(mut self, value: impl Into<String>) -> Self {
        self.paid_at = Some(value.into());
        self
    }

    pub fn payment_instrument(mut self, value: PaymentInstrument) -> Self {
        self.payment_instrument = Some(value);
        self
    }

    pub fn payment_method_details(mut self, value: PaymentPaymentMethodDetails) -> Self {
        self.payment_method_details = Some(value);
        self
    }

    pub fn payment_method_id(mut self, value: impl Into<String>) -> Self {
        self.payment_method_id = Some(value.into());
        self
    }

    pub fn payment_method_type(mut self, value: PaymentMethodTypes) -> Self {
        self.payment_method_type = Some(value);
        self
    }

    pub fn payment_rule_matches(mut self, value: Vec<PaymentRuleMatch>) -> Self {
        self.payment_rule_matches = Some(value);
        self
    }

    pub fn payments_failed(mut self, value: f64) -> Self {
        self.payments_failed = Some(value);
        self
    }

    pub fn presentment_refunded_amount(mut self, value: Money) -> Self {
        self.presentment_refunded_amount = Some(value);
        self
    }

    pub fn presentment_total(mut self, value: Money) -> Self {
        self.presentment_total = Some(value);
        self
    }

    pub fn product_id(mut self, value: impl Into<String>) -> Self {
        self.product_id = Some(value.into());
        self
    }

    pub fn promo_code_id(mut self, value: impl Into<String>) -> Self {
        self.promo_code_id = Some(value.into());
        self
    }

    pub fn quote_id(mut self, value: impl Into<String>) -> Self {
        self.quote_id = Some(value.into());
        self
    }

    pub fn recovery_url(mut self, value: impl Into<String>) -> Self {
        self.recovery_url = Some(value.into());
        self
    }

    pub fn refundable(mut self, value: bool) -> Self {
        self.refundable = Some(value);
        self
    }

    pub fn refunded_amount(mut self, value: Money) -> Self {
        self.refunded_amount = Some(value);
        self
    }

    pub fn refunded_at(mut self, value: impl Into<String>) -> Self {
        self.refunded_at = Some(value.into());
        self
    }

    pub fn resolution_center_ineligible_reason(
        mut self,
        value: PaymentResolutionCenterIneligibleReason,
    ) -> Self {
        self.resolution_center_ineligible_reason = Some(value);
        self
    }

    pub fn response_due_at(mut self, value: impl Into<String>) -> Self {
        self.response_due_at = Some(value.into());
        self
    }

    pub fn retryable(mut self, value: bool) -> Self {
        self.retryable = Some(value);
        self
    }

    pub fn risk_analysis(mut self, value: PaymentRiskAnalysis) -> Self {
        self.risk_analysis = Some(value);
        self
    }

    pub fn risk_score(mut self, value: f64) -> Self {
        self.risk_score = Some(value);
        self
    }

    pub fn risk_signals(mut self, value: HashMap<String, serde_json::Value>) -> Self {
        self.risk_signals = Some(value);
        self
    }

    pub fn settlement_time_at(mut self, value: impl Into<String>) -> Self {
        self.settlement_time_at = Some(value.into());
        self
    }

    pub fn shipment_id(mut self, value: impl Into<String>) -> Self {
        self.shipment_id = Some(value.into());
        self
    }

    pub fn shipping_address(mut self, value: PaymentAddress) -> Self {
        self.shipping_address = Some(value);
        self
    }

    pub fn statement_descriptor(mut self, value: impl Into<String>) -> Self {
        self.statement_descriptor = Some(value.into());
        self
    }

    pub fn status(mut self, value: ReceiptStatus) -> Self {
        self.status = Some(value);
        self
    }

    pub fn substatus(mut self, value: FriendlyReceiptStatus) -> Self {
        self.substatus = Some(value);
        self
    }

    pub fn subtotal(mut self, value: Money) -> Self {
        self.subtotal = Some(value);
        self
    }

    pub fn surcharge(mut self, value: Money) -> Self {
        self.surcharge = Some(value);
        self
    }

    pub fn tax(mut self, value: PaymentTax) -> Self {
        self.tax = Some(value);
        self
    }

    pub fn three_ds_verified(mut self, value: bool) -> Self {
        self.three_ds_verified = Some(value);
        self
    }

    pub fn total(mut self, value: Money) -> Self {
        self.total = Some(value);
        self
    }

    pub fn updated_at(mut self, value: impl Into<String>) -> Self {
        self.updated_at = Some(value.into());
        self
    }

    pub fn usd_total(mut self, value: Money) -> Self {
        self.usd_total = Some(value);
        self
    }

    pub fn user(mut self, value: UserSummary) -> Self {
        self.user = Some(value);
        self
    }

    pub fn user_agent(mut self, value: impl Into<String>) -> Self {
        self.user_agent = Some(value.into());
        self
    }

    pub fn variant_id(mut self, value: impl Into<String>) -> Self {
        self.variant_id = Some(value.into());
        self
    }

    pub fn verification_checks(mut self, value: PaymentVerificationChecks) -> Self {
        self.verification_checks = Some(value);
        self
    }

    pub fn voidable(mut self, value: bool) -> Self {
        self.voidable = Some(value);
        self
    }

    pub fn wuid(mut self, value: impl Into<String>) -> Self {
        self.wuid = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`Payment`].
    /// This method will fail if any of the following fields are not set:
    /// - [`amount_charged`](PaymentBuilder::amount_charged)
    /// - [`auto_refunded`](PaymentBuilder::auto_refunded)
    /// - [`created_at`](PaymentBuilder::created_at)
    /// - [`currency`](PaymentBuilder::currency)
    /// - [`holds`](PaymentBuilder::holds)
    /// - [`id`](PaymentBuilder::id)
    /// - [`line_items`](PaymentBuilder::line_items)
    /// - [`payment_rule_matches`](PaymentBuilder::payment_rule_matches)
    /// - [`payments_failed`](PaymentBuilder::payments_failed)
    /// - [`refundable`](PaymentBuilder::refundable)
    /// - [`retryable`](PaymentBuilder::retryable)
    /// - [`status`](PaymentBuilder::status)
    /// - [`substatus`](PaymentBuilder::substatus)
    /// - [`tax`](PaymentBuilder::tax)
    /// - [`three_ds_verified`](PaymentBuilder::three_ds_verified)
    /// - [`updated_at`](PaymentBuilder::updated_at)
    /// - [`voidable`](PaymentBuilder::voidable)
    pub fn build(self) -> Result<Payment, BuildError> {
        Ok(Payment {
            account_id: self.account_id,
            amount_after_fees: self.amount_after_fees,
            amount_charged: self
                .amount_charged
                .ok_or_else(|| BuildError::missing_field("amount_charged"))?,
            auto_capture_at: self.auto_capture_at,
            auto_refunded: self
                .auto_refunded
                .ok_or_else(|| BuildError::missing_field("auto_refunded"))?,
            billing_address: self.billing_address,
            billing_reason: self.billing_reason,
            capture_expires_at: self.capture_expires_at,
            checkout_configuration_id: self.checkout_configuration_id,
            checkout_origin: self.checkout_origin,
            checkout_session_id: self.checkout_session_id,
            checkout_surface: self.checkout_surface,
            client_secret: self.client_secret,
            created_at: self
                .created_at
                .ok_or_else(|| BuildError::missing_field("created_at"))?,
            currency: self
                .currency
                .ok_or_else(|| BuildError::missing_field("currency"))?,
            customer_email: self.customer_email,
            customer_phone: self.customer_phone,
            decline_code: self.decline_code,
            dispute_alerted_at: self.dispute_alerted_at,
            dispute_created_at: self.dispute_created_at,
            failure_message: self.failure_message,
            financing_installments_count: self.financing_installments_count,
            financing_max_qualified_amount: self.financing_max_qualified_amount,
            holds: self
                .holds
                .ok_or_else(|| BuildError::missing_field("holds"))?,
            id: self.id.ok_or_else(|| BuildError::missing_field("id"))?,
            insured: self.insured,
            ip_address: self.ip_address,
            last_payment_attempt_at: self.last_payment_attempt_at,
            line_items: self
                .line_items
                .ok_or_else(|| BuildError::missing_field("line_items"))?,
            member_id: self.member_id,
            membership_id: self.membership_id,
            metadata: self.metadata,
            missing_tracking: self.missing_tracking,
            needs_tracking: self.needs_tracking,
            next_payment_attempt_at: self.next_payment_attempt_at,
            paid_at: self.paid_at,
            payment_instrument: self.payment_instrument,
            payment_method_details: self.payment_method_details,
            payment_method_id: self.payment_method_id,
            payment_method_type: self.payment_method_type,
            payment_rule_matches: self
                .payment_rule_matches
                .ok_or_else(|| BuildError::missing_field("payment_rule_matches"))?,
            payments_failed: self
                .payments_failed
                .ok_or_else(|| BuildError::missing_field("payments_failed"))?,
            presentment_refunded_amount: self.presentment_refunded_amount,
            presentment_total: self.presentment_total,
            product_id: self.product_id,
            promo_code_id: self.promo_code_id,
            quote_id: self.quote_id,
            recovery_url: self.recovery_url,
            refundable: self
                .refundable
                .ok_or_else(|| BuildError::missing_field("refundable"))?,
            refunded_amount: self.refunded_amount,
            refunded_at: self.refunded_at,
            resolution_center_ineligible_reason: self.resolution_center_ineligible_reason,
            response_due_at: self.response_due_at,
            retryable: self
                .retryable
                .ok_or_else(|| BuildError::missing_field("retryable"))?,
            risk_analysis: self.risk_analysis,
            risk_score: self.risk_score,
            risk_signals: self.risk_signals,
            settlement_time_at: self.settlement_time_at,
            shipment_id: self.shipment_id,
            shipping_address: self.shipping_address,
            statement_descriptor: self.statement_descriptor,
            status: self
                .status
                .ok_or_else(|| BuildError::missing_field("status"))?,
            substatus: self
                .substatus
                .ok_or_else(|| BuildError::missing_field("substatus"))?,
            subtotal: self.subtotal,
            surcharge: self.surcharge,
            tax: self.tax.ok_or_else(|| BuildError::missing_field("tax"))?,
            three_ds_verified: self
                .three_ds_verified
                .ok_or_else(|| BuildError::missing_field("three_ds_verified"))?,
            total: self.total,
            updated_at: self
                .updated_at
                .ok_or_else(|| BuildError::missing_field("updated_at"))?,
            usd_total: self.usd_total,
            user: self.user,
            user_agent: self.user_agent,
            variant_id: self.variant_id,
            verification_checks: self.verification_checks,
            voidable: self
                .voidable
                .ok_or_else(|| BuildError::missing_field("voidable"))?,
            wuid: self.wuid,
        })
    }
}
