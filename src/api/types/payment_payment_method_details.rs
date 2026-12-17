pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct PaymentPaymentMethodDetails {
    /// The issuing bank's currency, as an ISO 4217 code. Null when it is not known.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub card_issuer_currency: Option<String>,
    /// Whether the card is prepaid. Null when it is not known.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub card_prepaid: Option<bool>,
    /// Whether the card's interchange fees are regulated. Null when it is not known.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub card_regulated: Option<bool>,
    /// Whether the issuer requires Strong Customer Authentication. Null when it is not known.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub card_sca_required: Option<bool>,
    /// The card product segment, such as consumer or commercial. Null when it is not known.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub card_segment: Option<String>,
    /// Whether 3D Secure shifted fraud liability to the issuer, based on the PARes status and then the electronic commerce indicator for the card network. Null when the result is unknown, such as an unfinished challenge (PARes `C`).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub liability_shifted: Option<bool>,
    /// The 3D Secure electronic commerce indicator, such as `05` or `06`. Null when the processor did not return one.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub three_ds_electronic_commerce_indicator: Option<String>,
    /// The 3D Secure PARes status of the charge, such as `Y` or `N`. Null when the processor did not return one.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub three_ds_pares_status: Option<String>,
    /// The 3D Secure version of the charge. Null when the processor did not return one.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub three_ds_version: Option<String>,
}

impl PaymentPaymentMethodDetails {
    pub fn builder() -> PaymentPaymentMethodDetailsBuilder {
        <PaymentPaymentMethodDetailsBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct PaymentPaymentMethodDetailsBuilder {
    card_issuer_currency: Option<String>,
    card_prepaid: Option<bool>,
    card_regulated: Option<bool>,
    card_sca_required: Option<bool>,
    card_segment: Option<String>,
    liability_shifted: Option<bool>,
    three_ds_electronic_commerce_indicator: Option<String>,
    three_ds_pares_status: Option<String>,
    three_ds_version: Option<String>,
}

impl PaymentPaymentMethodDetailsBuilder {
    pub fn card_issuer_currency(mut self, value: impl Into<String>) -> Self {
        self.card_issuer_currency = Some(value.into());
        self
    }

    pub fn card_prepaid(mut self, value: bool) -> Self {
        self.card_prepaid = Some(value);
        self
    }

    pub fn card_regulated(mut self, value: bool) -> Self {
        self.card_regulated = Some(value);
        self
    }

    pub fn card_sca_required(mut self, value: bool) -> Self {
        self.card_sca_required = Some(value);
        self
    }

    pub fn card_segment(mut self, value: impl Into<String>) -> Self {
        self.card_segment = Some(value.into());
        self
    }

    pub fn liability_shifted(mut self, value: bool) -> Self {
        self.liability_shifted = Some(value);
        self
    }

    pub fn three_ds_electronic_commerce_indicator(mut self, value: impl Into<String>) -> Self {
        self.three_ds_electronic_commerce_indicator = Some(value.into());
        self
    }

    pub fn three_ds_pares_status(mut self, value: impl Into<String>) -> Self {
        self.three_ds_pares_status = Some(value.into());
        self
    }

    pub fn three_ds_version(mut self, value: impl Into<String>) -> Self {
        self.three_ds_version = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`PaymentPaymentMethodDetails`].
    pub fn build(self) -> Result<PaymentPaymentMethodDetails, BuildError> {
        Ok(PaymentPaymentMethodDetails {
            card_issuer_currency: self.card_issuer_currency,
            card_prepaid: self.card_prepaid,
            card_regulated: self.card_regulated,
            card_sca_required: self.card_sca_required,
            card_segment: self.card_segment,
            liability_shifted: self.liability_shifted,
            three_ds_electronic_commerce_indicator: self.three_ds_electronic_commerce_indicator,
            three_ds_pares_status: self.three_ds_pares_status,
            three_ds_version: self.three_ds_version,
        })
    }
}
