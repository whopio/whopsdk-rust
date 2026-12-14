pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct CreateCheckoutConfigurationsRequest {
    /// Account ID, prefixed `biz_`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub account_id: Option<String>,
    /// Affiliate code to apply to the checkout.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub affiliate_code: Option<String>,
    /// Checkout appearance over the variant's and account's: hex colors, a font key and a corner shape.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub checkout_styling: Option<CreateCheckoutConfigurationsRequestCheckoutStyling>,
    /// Currency used for setup-mode payment method availability.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub currency: Option<String>,
    /// Custom key-value metadata copied to payments and memberships.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub metadata: Option<HashMap<String, serde_json::Value>>,
    /// Controls whether checkout charges the buyer immediately or saves payment details for later. Defaults to `payment`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub mode: Option<CreateCheckoutConfigurationsRequestMode>,
    /// Payment method overrides for this checkout. `null` uses the variant or platform defaults.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub payment_method_configuration:
        Option<CreateCheckoutConfigurationsRequestPaymentMethodConfiguration>,
    /// URL customers are sent to after checkout.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub redirect_url: Option<String>,
    /// 3D Secure behavior for supported on-session card payments. `mandate_challenge` requires a 3DS challenge before payment processing. `mandate_if_required` mandates a challenge only when the payment processor requires it. `frictionless_if_required` uses the regular frictionless 3DS flow. Payments of $1,000 or more use `mandate_if_required` unless `mandate_challenge` is selected. Risk and authentication recovery requirements can override the preference. Applies in setup mode. In setup mode, `null` uses frictionless 3DS. Payment mode uses the variant policy.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub three_ds_level: Option<CreateCheckoutConfigurationsRequestThreeDsLevel>,
    /// `once_per_variant` skips repeat trials. `always` ignores history and requires `plan:update`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub trial_eligibility: Option<CreateCheckoutConfigurationsRequestTrialEligibility>,
    /// Variant attributes used to create or find a variant for this checkout configuration. Mutually exclusive with `variant_id`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub variant: Option<CreateCheckoutConfigurationsRequestVariant>,
    /// Existing variant ID, prefixed `plan_`. Mutually exclusive with `variant`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub variant_id: Option<String>,
}

impl CreateCheckoutConfigurationsRequest {
    pub fn builder() -> CreateCheckoutConfigurationsRequestBuilder {
        <CreateCheckoutConfigurationsRequestBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct CreateCheckoutConfigurationsRequestBuilder {
    account_id: Option<String>,
    affiliate_code: Option<String>,
    checkout_styling: Option<CreateCheckoutConfigurationsRequestCheckoutStyling>,
    currency: Option<String>,
    metadata: Option<HashMap<String, serde_json::Value>>,
    mode: Option<CreateCheckoutConfigurationsRequestMode>,
    payment_method_configuration:
        Option<CreateCheckoutConfigurationsRequestPaymentMethodConfiguration>,
    redirect_url: Option<String>,
    three_ds_level: Option<CreateCheckoutConfigurationsRequestThreeDsLevel>,
    trial_eligibility: Option<CreateCheckoutConfigurationsRequestTrialEligibility>,
    variant: Option<CreateCheckoutConfigurationsRequestVariant>,
    variant_id: Option<String>,
}

impl CreateCheckoutConfigurationsRequestBuilder {
    pub fn account_id(mut self, value: impl Into<String>) -> Self {
        self.account_id = Some(value.into());
        self
    }

    pub fn affiliate_code(mut self, value: impl Into<String>) -> Self {
        self.affiliate_code = Some(value.into());
        self
    }

    pub fn checkout_styling(
        mut self,
        value: CreateCheckoutConfigurationsRequestCheckoutStyling,
    ) -> Self {
        self.checkout_styling = Some(value);
        self
    }

    pub fn currency(mut self, value: impl Into<String>) -> Self {
        self.currency = Some(value.into());
        self
    }

    pub fn metadata(mut self, value: HashMap<String, serde_json::Value>) -> Self {
        self.metadata = Some(value);
        self
    }

    pub fn mode(mut self, value: CreateCheckoutConfigurationsRequestMode) -> Self {
        self.mode = Some(value);
        self
    }

    pub fn payment_method_configuration(
        mut self,
        value: CreateCheckoutConfigurationsRequestPaymentMethodConfiguration,
    ) -> Self {
        self.payment_method_configuration = Some(value);
        self
    }

    pub fn redirect_url(mut self, value: impl Into<String>) -> Self {
        self.redirect_url = Some(value.into());
        self
    }

    pub fn three_ds_level(
        mut self,
        value: CreateCheckoutConfigurationsRequestThreeDsLevel,
    ) -> Self {
        self.three_ds_level = Some(value);
        self
    }

    pub fn trial_eligibility(
        mut self,
        value: CreateCheckoutConfigurationsRequestTrialEligibility,
    ) -> Self {
        self.trial_eligibility = Some(value);
        self
    }

    pub fn variant(mut self, value: CreateCheckoutConfigurationsRequestVariant) -> Self {
        self.variant = Some(value);
        self
    }

    pub fn variant_id(mut self, value: impl Into<String>) -> Self {
        self.variant_id = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`CreateCheckoutConfigurationsRequest`].
    pub fn build(self) -> Result<CreateCheckoutConfigurationsRequest, BuildError> {
        Ok(CreateCheckoutConfigurationsRequest {
            account_id: self.account_id,
            affiliate_code: self.affiliate_code,
            checkout_styling: self.checkout_styling,
            currency: self.currency,
            metadata: self.metadata,
            mode: self.mode,
            payment_method_configuration: self.payment_method_configuration,
            redirect_url: self.redirect_url,
            three_ds_level: self.three_ds_level,
            trial_eligibility: self.trial_eligibility,
            variant: self.variant,
            variant_id: self.variant_id,
        })
    }
}
