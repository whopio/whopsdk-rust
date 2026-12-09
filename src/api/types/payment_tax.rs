pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct PaymentTax {
    /// Total tax collected in the settlement `currency`, including any tax on buyer fees. Equals `charged_amount` when no currency conversion occurred. Refunds do not reduce this amount. Zero when tax calculated to zero. `null` when no tax amount was recorded.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub amount: Option<Money>,
    /// How tax relates to `subtotal` and `total`. With `inclusive`, tax is already inside `subtotal` and `total`. With `exclusive`, tax is outside `subtotal` and added on top into `total`. `null` when no tax behavior was recorded.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub behavior: Option<ReceiptTaxBehaviors>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub breakdown: Option<Vec<PaymentTaxJurisdiction>>,
    /// Total tax collected in the currency of `amount_charged`, including any tax on buyer fees. Equals `amount` when no currency conversion occurred. Equals `presentment_amount` when recorded and buyer fees carry no tax. The `amount` values in `breakdown` sum to this figure. Refunds do not reduce this amount. Zero when tax calculated to zero. `null` when no tax amount was recorded.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub charged_amount: Option<Money>,
    /// Tax collected on the items, in the currency displayed to the buyer (`presentment_total` and `amount_charged`). Excludes tax on buyer fees. Equals `charged_amount` when buyer fees carry no tax and this field is recorded. Refunds do not reduce this amount. Zero when tax calculated to zero. `null` when no presentment tax amount was recorded.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub presentment_amount: Option<Money>,
    /// Collected tax returned to the buyer so far, in the settlement `currency`. Matches the currency of `tax.amount` and the payment's `refunded_amount`. Refunds increase this field and leave `amount`, `charged_amount`, `presentment_amount`, and `breakdown` unchanged. Zero when no tax was collected or refunded.
    #[serde(default)]
    pub refunded_amount: Money,
}

impl PaymentTax {
    pub fn builder() -> PaymentTaxBuilder {
        <PaymentTaxBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct PaymentTaxBuilder {
    amount: Option<Money>,
    behavior: Option<ReceiptTaxBehaviors>,
    breakdown: Option<Vec<PaymentTaxJurisdiction>>,
    charged_amount: Option<Money>,
    presentment_amount: Option<Money>,
    refunded_amount: Option<Money>,
}

impl PaymentTaxBuilder {
    pub fn amount(mut self, value: Money) -> Self {
        self.amount = Some(value);
        self
    }

    pub fn behavior(mut self, value: ReceiptTaxBehaviors) -> Self {
        self.behavior = Some(value);
        self
    }

    pub fn breakdown(mut self, value: Vec<PaymentTaxJurisdiction>) -> Self {
        self.breakdown = Some(value);
        self
    }

    pub fn charged_amount(mut self, value: Money) -> Self {
        self.charged_amount = Some(value);
        self
    }

    pub fn presentment_amount(mut self, value: Money) -> Self {
        self.presentment_amount = Some(value);
        self
    }

    pub fn refunded_amount(mut self, value: Money) -> Self {
        self.refunded_amount = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`PaymentTax`].
    /// This method will fail if any of the following fields are not set:
    /// - [`refunded_amount`](PaymentTaxBuilder::refunded_amount)
    pub fn build(self) -> Result<PaymentTax, BuildError> {
        Ok(PaymentTax {
            amount: self.amount,
            behavior: self.behavior,
            breakdown: self.breakdown,
            charged_amount: self.charged_amount,
            presentment_amount: self.presentment_amount,
            refunded_amount: self
                .refunded_amount
                .ok_or_else(|| BuildError::missing_field("refunded_amount"))?,
        })
    }
}
