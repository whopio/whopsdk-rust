pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct UpdateVariantsRequest {
    /// Whether this variant accepts local currency payments via adaptive pricing.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub adaptive_pricing_enabled: Option<bool>,
    /// Whether more than one unit can be purchased in an order. Renewal variants cannot enable it. When `false`, checkouts, carts, and invoices reject a quantity above 1.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub allow_multiple_quantity: Option<bool>,
    /// Attribute values that make this variant one variant of its product, as a map of attribute name to value, e.g. `{"size": "Large", "color": "Blue"}`. Names are normalized to snake_case identifiers (`Ring Size` becomes `ring_size`) and come back in alphabetical order. Every variant on a product must carry the same attribute names and a distinct set of values. Send `null` to make the variant an ordinary pricing option again.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub attributes: Option<HashMap<String, serde_json::Value>>,
    /// Recurring billing interval in days, such as 30 for monthly or 365 for annual.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub billing_period: Option<i64>,
    /// How long the retention discount lasts: `0` forever, `1` the next payment only, or a number of calendar months from when the customer accepts it. Required when `offer_cancel_discount` is true.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cancel_discount_intervals: Option<i64>,
    /// Percentage taken off each discounted renewal, as a whole number from 1 to 100. Required when `offer_cancel_discount` is true.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cancel_discount_percentage: Option<i64>,
    /// Checkout styling overrides for this variant. `background_color` and `button_color` take six-digit hex colors such as `#0B1117`. `font_family` is one of `system`, `roboto`, `open_sans`. `border_style` is one of `rounded`, `pill`, `rectangular`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub checkout_styling: Option<HashMap<String, serde_json::Value>>,
    /// The three-letter ISO currency code for the variant's pricing. Defaults to USD.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub currency: Option<String>,
    /// An array of custom field definitions to collect from customers at checkout. On update, omitting this field leaves existing custom fields unchanged. Send an empty array to clear them.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub custom_fields: Option<Vec<UpdateVariantsRequestCustomFieldsItem>>,
    /// A text description of the variant displayed to customers on the product page. Maximum 1000 characters.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    /// Access duration in days before the membership expires.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub expiration_days: Option<i64>,
    /// An image displayed on the product page to represent this variant.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub image: Option<UpdateVariantsRequestImage>,
    /// Initial amount charged in the variant's currency, such as 10.43 for $10.43. A paid fiat variant charges at least 1.00 in its currency. Use 0 for free. `null` is rejected.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub initial_price: Option<f64>,
    /// Private notes visible only to the account owner. Not shown to customers.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub internal_notes: Option<String>,
    /// Custom key-value pairs to store on the variant. Included in webhook payloads for payment and membership events. Max 50 keys, 100 chars per key, 500 chars per string value. Reserved keys are validated on save. `custom_cta` is the checkout button label, such as `subscribe` or `get_offer`. `custom_cta_url` is the web or `tel:` link it opens. `subscription_starts_at` is an ISO 8601 time when a `renewal` variant's first billing period starts. It can't be combined with a free trial or split pay.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub metadata: Option<HashMap<String, serde_json::Value>>,
    /// Whether to offer a retention discount when a customer attempts to cancel.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub offer_cancel_discount: Option<bool>,
    /// Override the default tax classification for this specific variant.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub override_tax_type: Option<String>,
    /// Explicit payment method configuration for the variant. When not provided, the account's defaults apply. Send at least one of `enabled` or `disabled`; an omitted one is empty.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub payment_method_configuration: Option<UpdateVariantsRequestPaymentMethodConfiguration>,
    /// Sales method for this variant.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub release_method: Option<String>,
    /// The amount charged each billing period for recurring variants, in the variant's currency. A paid fiat variant charges at least 1.00 in its currency. `null` is rejected.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub renewal_price: Option<f64>,
    /// Stock keeping unit for this variant. Maximum 100 characters. Free text, not enforced unique.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sku: Option<String>,
    /// Installment payments required before the subscription pauses, from 2 to 115. Only valid on `renewal` variants.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub split_pay_required_payments: Option<i64>,
    /// The maximum number of units available for purchase. Ignored when unlimited_stock is true. `null` is rejected.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub stock: Option<i64>,
    /// The number of units to add to the current stock. Use a negative number to remove units. The change applies after the other changes in this request, to the stock at that time. This keeps a sale made at the same time. Do not send 0, and do not send it with `stock`. A variant with unlimited stock, or a change that takes the stock below 0, returns a `409`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub stock_adjustment: Option<i64>,
    /// A comparison price displayed with a strikethrough for the initial price.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub strike_through_initial_price: Option<f64>,
    /// A comparison price displayed with a strikethrough for the renewal price.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub strike_through_renewal_price: Option<f64>,
    /// 3D Secure behavior for supported on-session card payments. `mandate_challenge` requires a 3DS challenge before payment processing; `mandate_if_required` mandates a challenge only when the payment processor requires it; `frictionless_if_required` uses the regular frictionless 3DS flow. Payments of $1,000 or more use `mandate_if_required` unless `mandate_challenge` is selected. Risk and authentication recovery requirements can override the preference. Send `null` to inherit the account default.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub three_ds_level: Option<UpdateVariantsRequestThreeDsLevel>,
    /// The display name of the variant shown to customers on the product page. Maximum 80 characters.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub title: Option<String>,
    /// Free trial duration before the first recurring charge.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub trial_period_days: Option<i64>,
    /// Whether the variant has unlimited stock. When true, the stock field is ignored.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub unlimited_stock: Option<bool>,
    /// Whether the variant is visible to customers or hidden from public view.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub visibility: Option<String>,
}

impl UpdateVariantsRequest {
    pub fn builder() -> UpdateVariantsRequestBuilder {
        <UpdateVariantsRequestBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct UpdateVariantsRequestBuilder {
    adaptive_pricing_enabled: Option<bool>,
    allow_multiple_quantity: Option<bool>,
    attributes: Option<HashMap<String, serde_json::Value>>,
    billing_period: Option<i64>,
    cancel_discount_intervals: Option<i64>,
    cancel_discount_percentage: Option<i64>,
    checkout_styling: Option<HashMap<String, serde_json::Value>>,
    currency: Option<String>,
    custom_fields: Option<Vec<UpdateVariantsRequestCustomFieldsItem>>,
    description: Option<String>,
    expiration_days: Option<i64>,
    image: Option<UpdateVariantsRequestImage>,
    initial_price: Option<f64>,
    internal_notes: Option<String>,
    metadata: Option<HashMap<String, serde_json::Value>>,
    offer_cancel_discount: Option<bool>,
    override_tax_type: Option<String>,
    payment_method_configuration: Option<UpdateVariantsRequestPaymentMethodConfiguration>,
    release_method: Option<String>,
    renewal_price: Option<f64>,
    sku: Option<String>,
    split_pay_required_payments: Option<i64>,
    stock: Option<i64>,
    stock_adjustment: Option<i64>,
    strike_through_initial_price: Option<f64>,
    strike_through_renewal_price: Option<f64>,
    three_ds_level: Option<UpdateVariantsRequestThreeDsLevel>,
    title: Option<String>,
    trial_period_days: Option<i64>,
    unlimited_stock: Option<bool>,
    visibility: Option<String>,
}

impl UpdateVariantsRequestBuilder {
    pub fn adaptive_pricing_enabled(mut self, value: bool) -> Self {
        self.adaptive_pricing_enabled = Some(value);
        self
    }

    pub fn allow_multiple_quantity(mut self, value: bool) -> Self {
        self.allow_multiple_quantity = Some(value);
        self
    }

    pub fn attributes(mut self, value: HashMap<String, serde_json::Value>) -> Self {
        self.attributes = Some(value);
        self
    }

    pub fn billing_period(mut self, value: i64) -> Self {
        self.billing_period = Some(value);
        self
    }

    pub fn cancel_discount_intervals(mut self, value: i64) -> Self {
        self.cancel_discount_intervals = Some(value);
        self
    }

    pub fn cancel_discount_percentage(mut self, value: i64) -> Self {
        self.cancel_discount_percentage = Some(value);
        self
    }

    pub fn checkout_styling(mut self, value: HashMap<String, serde_json::Value>) -> Self {
        self.checkout_styling = Some(value);
        self
    }

    pub fn currency(mut self, value: impl Into<String>) -> Self {
        self.currency = Some(value.into());
        self
    }

    pub fn custom_fields(mut self, value: Vec<UpdateVariantsRequestCustomFieldsItem>) -> Self {
        self.custom_fields = Some(value);
        self
    }

    pub fn description(mut self, value: impl Into<String>) -> Self {
        self.description = Some(value.into());
        self
    }

    pub fn expiration_days(mut self, value: i64) -> Self {
        self.expiration_days = Some(value);
        self
    }

    pub fn image(mut self, value: UpdateVariantsRequestImage) -> Self {
        self.image = Some(value);
        self
    }

    pub fn initial_price(mut self, value: f64) -> Self {
        self.initial_price = Some(value);
        self
    }

    pub fn internal_notes(mut self, value: impl Into<String>) -> Self {
        self.internal_notes = Some(value.into());
        self
    }

    pub fn metadata(mut self, value: HashMap<String, serde_json::Value>) -> Self {
        self.metadata = Some(value);
        self
    }

    pub fn offer_cancel_discount(mut self, value: bool) -> Self {
        self.offer_cancel_discount = Some(value);
        self
    }

    pub fn override_tax_type(mut self, value: impl Into<String>) -> Self {
        self.override_tax_type = Some(value.into());
        self
    }

    pub fn payment_method_configuration(
        mut self,
        value: UpdateVariantsRequestPaymentMethodConfiguration,
    ) -> Self {
        self.payment_method_configuration = Some(value);
        self
    }

    pub fn release_method(mut self, value: impl Into<String>) -> Self {
        self.release_method = Some(value.into());
        self
    }

    pub fn renewal_price(mut self, value: f64) -> Self {
        self.renewal_price = Some(value);
        self
    }

    pub fn sku(mut self, value: impl Into<String>) -> Self {
        self.sku = Some(value.into());
        self
    }

    pub fn split_pay_required_payments(mut self, value: i64) -> Self {
        self.split_pay_required_payments = Some(value);
        self
    }

    pub fn stock(mut self, value: i64) -> Self {
        self.stock = Some(value);
        self
    }

    pub fn stock_adjustment(mut self, value: i64) -> Self {
        self.stock_adjustment = Some(value);
        self
    }

    pub fn strike_through_initial_price(mut self, value: f64) -> Self {
        self.strike_through_initial_price = Some(value);
        self
    }

    pub fn strike_through_renewal_price(mut self, value: f64) -> Self {
        self.strike_through_renewal_price = Some(value);
        self
    }

    pub fn three_ds_level(mut self, value: UpdateVariantsRequestThreeDsLevel) -> Self {
        self.three_ds_level = Some(value);
        self
    }

    pub fn title(mut self, value: impl Into<String>) -> Self {
        self.title = Some(value.into());
        self
    }

    pub fn trial_period_days(mut self, value: i64) -> Self {
        self.trial_period_days = Some(value);
        self
    }

    pub fn unlimited_stock(mut self, value: bool) -> Self {
        self.unlimited_stock = Some(value);
        self
    }

    pub fn visibility(mut self, value: impl Into<String>) -> Self {
        self.visibility = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`UpdateVariantsRequest`].
    pub fn build(self) -> Result<UpdateVariantsRequest, BuildError> {
        Ok(UpdateVariantsRequest {
            adaptive_pricing_enabled: self.adaptive_pricing_enabled,
            allow_multiple_quantity: self.allow_multiple_quantity,
            attributes: self.attributes,
            billing_period: self.billing_period,
            cancel_discount_intervals: self.cancel_discount_intervals,
            cancel_discount_percentage: self.cancel_discount_percentage,
            checkout_styling: self.checkout_styling,
            currency: self.currency,
            custom_fields: self.custom_fields,
            description: self.description,
            expiration_days: self.expiration_days,
            image: self.image,
            initial_price: self.initial_price,
            internal_notes: self.internal_notes,
            metadata: self.metadata,
            offer_cancel_discount: self.offer_cancel_discount,
            override_tax_type: self.override_tax_type,
            payment_method_configuration: self.payment_method_configuration,
            release_method: self.release_method,
            renewal_price: self.renewal_price,
            sku: self.sku,
            split_pay_required_payments: self.split_pay_required_payments,
            stock: self.stock,
            stock_adjustment: self.stock_adjustment,
            strike_through_initial_price: self.strike_through_initial_price,
            strike_through_renewal_price: self.strike_through_renewal_price,
            three_ds_level: self.three_ds_level,
            title: self.title,
            trial_period_days: self.trial_period_days,
            unlimited_stock: self.unlimited_stock,
            visibility: self.visibility,
        })
    }
}
