pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct RetrieveCheckoutConfigurationsResponse {
    /// Account ID, prefixed `biz_`.
    #[serde(default)]
    pub account_id: String,
    /// Affiliate code applied at checkout, or `null` when none is set.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub affiliate_code: Option<String>,
    /// When the checkout configuration was created, as an ISO 8601 timestamp.
    #[serde(default)]
    pub created_at: String,
    /// Currency used for setup-mode payment method availability. Defaults to `usd` when omitted.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub currency: Option<String>,
    /// The configuration governing a checkout mounted from this configuration, resolved through every layer: its own overrides, the variant's and the account's. It has the shape a session's `payment_method_configuration` carries. Apply it over the payment method types catalogue for the offerable set. `null` means platform defaults. `payment_method_configuration` stays this configuration's own editable override.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub effective_payment_method_configuration:
        Option<RetrieveCheckoutConfigurationsResponseEffectivePaymentMethodConfiguration>,
    /// Checkout configuration ID, prefixed `ch_`.
    #[serde(default)]
    pub id: String,
    /// Custom key-value metadata copied to payments and memberships. `null` without the `checkout_configuration:basic:read` scope.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub metadata: Option<HashMap<String, serde_json::Value>>,
    /// Controls whether checkout charges the buyer immediately or saves payment details for later.
    pub mode: RetrieveCheckoutConfigurationsResponseMode,
    /// Payment method overrides for this checkout. `null` when it uses the variant or platform defaults.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub payment_method_configuration:
        Option<RetrieveCheckoutConfigurationsResponsePaymentMethodConfiguration>,
    /// Checkout URL you can send to customers.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub purchase_url: Option<String>,
    /// URL customers are sent to after checkout, or `null` when no redirect is configured.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub redirect_url: Option<String>,
    /// 3D Secure behavior for supported on-session card payments. `mandate_challenge` requires a 3DS challenge before payment processing. `mandate_if_required` mandates a challenge only when the payment processor requires it. `frictionless_if_required` uses the regular frictionless 3DS flow. Payments of $1,000 or more use `mandate_if_required` unless `mandate_challenge` is selected. Risk and authentication recovery requirements can override the preference. Applies in setup mode. In setup mode, `null` uses frictionless 3DS. Payment mode uses the variant policy.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub three_ds_level: Option<RetrieveCheckoutConfigurationsResponseThreeDsLevel>,
    /// Free trial eligibility for the checkout variant. `once_per_variant` skips the trial if the buyer previously held the variant. `always` applies the configured trial regardless of buyer history.
    pub trial_eligibility: RetrieveCheckoutConfigurationsResponseTrialEligibility,
    /// When the checkout configuration was last updated, as an ISO 8601 timestamp.
    #[serde(default)]
    pub updated_at: String,
    /// Variant used for payment checkout. `null` in setup mode.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub variant: Option<RetrieveCheckoutConfigurationsResponseVariant>,
}

impl RetrieveCheckoutConfigurationsResponse {
    pub fn builder() -> RetrieveCheckoutConfigurationsResponseBuilder {
        <RetrieveCheckoutConfigurationsResponseBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct RetrieveCheckoutConfigurationsResponseBuilder {
    account_id: Option<String>,
    affiliate_code: Option<String>,
    created_at: Option<String>,
    currency: Option<String>,
    effective_payment_method_configuration:
        Option<RetrieveCheckoutConfigurationsResponseEffectivePaymentMethodConfiguration>,
    id: Option<String>,
    metadata: Option<HashMap<String, serde_json::Value>>,
    mode: Option<RetrieveCheckoutConfigurationsResponseMode>,
    payment_method_configuration:
        Option<RetrieveCheckoutConfigurationsResponsePaymentMethodConfiguration>,
    purchase_url: Option<String>,
    redirect_url: Option<String>,
    three_ds_level: Option<RetrieveCheckoutConfigurationsResponseThreeDsLevel>,
    trial_eligibility: Option<RetrieveCheckoutConfigurationsResponseTrialEligibility>,
    updated_at: Option<String>,
    variant: Option<RetrieveCheckoutConfigurationsResponseVariant>,
}

impl RetrieveCheckoutConfigurationsResponseBuilder {
    pub fn account_id(mut self, value: impl Into<String>) -> Self {
        self.account_id = Some(value.into());
        self
    }

    pub fn affiliate_code(mut self, value: impl Into<String>) -> Self {
        self.affiliate_code = Some(value.into());
        self
    }

    pub fn created_at(mut self, value: impl Into<String>) -> Self {
        self.created_at = Some(value.into());
        self
    }

    pub fn currency(mut self, value: impl Into<String>) -> Self {
        self.currency = Some(value.into());
        self
    }

    pub fn effective_payment_method_configuration(
        mut self,
        value: RetrieveCheckoutConfigurationsResponseEffectivePaymentMethodConfiguration,
    ) -> Self {
        self.effective_payment_method_configuration = Some(value);
        self
    }

    pub fn id(mut self, value: impl Into<String>) -> Self {
        self.id = Some(value.into());
        self
    }

    pub fn metadata(mut self, value: HashMap<String, serde_json::Value>) -> Self {
        self.metadata = Some(value);
        self
    }

    pub fn mode(mut self, value: RetrieveCheckoutConfigurationsResponseMode) -> Self {
        self.mode = Some(value);
        self
    }

    pub fn payment_method_configuration(
        mut self,
        value: RetrieveCheckoutConfigurationsResponsePaymentMethodConfiguration,
    ) -> Self {
        self.payment_method_configuration = Some(value);
        self
    }

    pub fn purchase_url(mut self, value: impl Into<String>) -> Self {
        self.purchase_url = Some(value.into());
        self
    }

    pub fn redirect_url(mut self, value: impl Into<String>) -> Self {
        self.redirect_url = Some(value.into());
        self
    }

    pub fn three_ds_level(
        mut self,
        value: RetrieveCheckoutConfigurationsResponseThreeDsLevel,
    ) -> Self {
        self.three_ds_level = Some(value);
        self
    }

    pub fn trial_eligibility(
        mut self,
        value: RetrieveCheckoutConfigurationsResponseTrialEligibility,
    ) -> Self {
        self.trial_eligibility = Some(value);
        self
    }

    pub fn updated_at(mut self, value: impl Into<String>) -> Self {
        self.updated_at = Some(value.into());
        self
    }

    pub fn variant(mut self, value: RetrieveCheckoutConfigurationsResponseVariant) -> Self {
        self.variant = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`RetrieveCheckoutConfigurationsResponse`].
    /// This method will fail if any of the following fields are not set:
    /// - [`account_id`](RetrieveCheckoutConfigurationsResponseBuilder::account_id)
    /// - [`created_at`](RetrieveCheckoutConfigurationsResponseBuilder::created_at)
    /// - [`id`](RetrieveCheckoutConfigurationsResponseBuilder::id)
    /// - [`mode`](RetrieveCheckoutConfigurationsResponseBuilder::mode)
    /// - [`trial_eligibility`](RetrieveCheckoutConfigurationsResponseBuilder::trial_eligibility)
    /// - [`updated_at`](RetrieveCheckoutConfigurationsResponseBuilder::updated_at)
    pub fn build(self) -> Result<RetrieveCheckoutConfigurationsResponse, BuildError> {
        Ok(RetrieveCheckoutConfigurationsResponse {
            account_id: self
                .account_id
                .ok_or_else(|| BuildError::missing_field("account_id"))?,
            affiliate_code: self.affiliate_code,
            created_at: self
                .created_at
                .ok_or_else(|| BuildError::missing_field("created_at"))?,
            currency: self.currency,
            effective_payment_method_configuration: self.effective_payment_method_configuration,
            id: self.id.ok_or_else(|| BuildError::missing_field("id"))?,
            metadata: self.metadata,
            mode: self.mode.ok_or_else(|| BuildError::missing_field("mode"))?,
            payment_method_configuration: self.payment_method_configuration,
            purchase_url: self.purchase_url,
            redirect_url: self.redirect_url,
            three_ds_level: self.three_ds_level,
            trial_eligibility: self
                .trial_eligibility
                .ok_or_else(|| BuildError::missing_field("trial_eligibility"))?,
            updated_at: self
                .updated_at
                .ok_or_else(|| BuildError::missing_field("updated_at"))?,
            variant: self.variant,
        })
    }
}
