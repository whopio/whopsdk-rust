pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct PaymentTaxJurisdiction {
    /// Tax collected at this rate, in the currency of `amount_charged`. All row `amount` values in `tax.breakdown` sum to `tax.charged_amount`. Unchanged after refunds.
    #[serde(default)]
    pub amount: Money,
    /// Name that the tax provider gives the rate, for example `GENERAL STATE SALES TAX`. `null` when the tax provider names none.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub label: Option<String>,
    /// Level of the jurisdiction that charges the tax. `null` when the tax provider reports no level, or a level outside this list.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub level: Option<PaymentTaxJurisdictionLevel>,
    /// Name of the jurisdiction as the tax provider reports it, for example `Illinois` or `Chicago`. A country can appear as its ISO 3166-1 alpha-2 code.
    #[serde(default)]
    pub name: String,
    /// Tax rate as a percentage, where `6.25` means 6.25%. `null` when the tax provider reports no rate.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers::option")]
    pub percentage: Option<f64>,
    /// Kind of tax, for example `sales`, `vat` or `gst`. `null` when the tax provider names none.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tax_kind: Option<String>,
    /// Pre-tax amount that this jurisdiction rate applies to, in the currency of `amount_charged`. Unchanged after refunds.
    #[serde(default)]
    pub taxable_amount: Money,
}

impl PaymentTaxJurisdiction {
    pub fn builder() -> PaymentTaxJurisdictionBuilder {
        <PaymentTaxJurisdictionBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct PaymentTaxJurisdictionBuilder {
    amount: Option<Money>,
    label: Option<String>,
    level: Option<PaymentTaxJurisdictionLevel>,
    name: Option<String>,
    percentage: Option<f64>,
    tax_kind: Option<String>,
    taxable_amount: Option<Money>,
}

impl PaymentTaxJurisdictionBuilder {
    pub fn amount(mut self, value: Money) -> Self {
        self.amount = Some(value);
        self
    }

    pub fn label(mut self, value: impl Into<String>) -> Self {
        self.label = Some(value.into());
        self
    }

    pub fn level(mut self, value: PaymentTaxJurisdictionLevel) -> Self {
        self.level = Some(value);
        self
    }

    pub fn name(mut self, value: impl Into<String>) -> Self {
        self.name = Some(value.into());
        self
    }

    pub fn percentage(mut self, value: f64) -> Self {
        self.percentage = Some(value);
        self
    }

    pub fn tax_kind(mut self, value: impl Into<String>) -> Self {
        self.tax_kind = Some(value.into());
        self
    }

    pub fn taxable_amount(mut self, value: Money) -> Self {
        self.taxable_amount = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`PaymentTaxJurisdiction`].
    /// This method will fail if any of the following fields are not set:
    /// - [`amount`](PaymentTaxJurisdictionBuilder::amount)
    /// - [`name`](PaymentTaxJurisdictionBuilder::name)
    /// - [`taxable_amount`](PaymentTaxJurisdictionBuilder::taxable_amount)
    pub fn build(self) -> Result<PaymentTaxJurisdiction, BuildError> {
        Ok(PaymentTaxJurisdiction {
            amount: self
                .amount
                .ok_or_else(|| BuildError::missing_field("amount"))?,
            label: self.label,
            level: self.level,
            name: self.name.ok_or_else(|| BuildError::missing_field("name"))?,
            percentage: self.percentage,
            tax_kind: self.tax_kind,
            taxable_amount: self
                .taxable_amount
                .ok_or_else(|| BuildError::missing_field("taxable_amount"))?,
        })
    }
}
