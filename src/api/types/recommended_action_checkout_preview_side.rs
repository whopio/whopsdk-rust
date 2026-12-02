pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct RecommendedActionCheckoutPreviewSide {
    /// The checkout's appearance, resolved plan first, then account. `null` when nobody set any.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub branding: Option<CheckoutSessionBranding>,
    /// The configuration governing the checkout's payment methods, resolved plan first, then account. Apply it over the payment method types catalogue for the offerable set. `null` means platform defaults apply.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub payment_method_configuration: Option<CheckoutSessionPaymentMethodConfiguration>,
}

impl RecommendedActionCheckoutPreviewSide {
    pub fn builder() -> RecommendedActionCheckoutPreviewSideBuilder {
        <RecommendedActionCheckoutPreviewSideBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct RecommendedActionCheckoutPreviewSideBuilder {
    branding: Option<CheckoutSessionBranding>,
    payment_method_configuration: Option<CheckoutSessionPaymentMethodConfiguration>,
}

impl RecommendedActionCheckoutPreviewSideBuilder {
    pub fn branding(mut self, value: CheckoutSessionBranding) -> Self {
        self.branding = Some(value);
        self
    }

    pub fn payment_method_configuration(
        mut self,
        value: CheckoutSessionPaymentMethodConfiguration,
    ) -> Self {
        self.payment_method_configuration = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`RecommendedActionCheckoutPreviewSide`].
    pub fn build(self) -> Result<RecommendedActionCheckoutPreviewSide, BuildError> {
        Ok(RecommendedActionCheckoutPreviewSide {
            branding: self.branding,
            payment_method_configuration: self.payment_method_configuration,
        })
    }
}
