pub use crate::prelude::*;

/// The amount taken off, in the currency of the sale.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct PaymentRegisterDiscountFlatAmountAmountOff {
    /// The amount in major units, as a decimal string. For example, `"2.50"` is two dollars fifty. It must be more than 0. It can't have more decimal places than the currency.
    pub amount: PaymentRegisterDiscountFlatAmountAmountOffAmount,
    /// Three-letter ISO 4217 currency code. It must be the currency of the sale.
    #[serde(default)]
    pub currency: String,
}

impl PaymentRegisterDiscountFlatAmountAmountOff {
    pub fn builder() -> PaymentRegisterDiscountFlatAmountAmountOffBuilder {
        <PaymentRegisterDiscountFlatAmountAmountOffBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct PaymentRegisterDiscountFlatAmountAmountOffBuilder {
    amount: Option<PaymentRegisterDiscountFlatAmountAmountOffAmount>,
    currency: Option<String>,
}

impl PaymentRegisterDiscountFlatAmountAmountOffBuilder {
    pub fn amount(mut self, value: PaymentRegisterDiscountFlatAmountAmountOffAmount) -> Self {
        self.amount = Some(value);
        self
    }

    pub fn currency(mut self, value: impl Into<String>) -> Self {
        self.currency = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`PaymentRegisterDiscountFlatAmountAmountOff`].
    /// This method will fail if any of the following fields are not set:
    /// - [`amount`](PaymentRegisterDiscountFlatAmountAmountOffBuilder::amount)
    /// - [`currency`](PaymentRegisterDiscountFlatAmountAmountOffBuilder::currency)
    pub fn build(self) -> Result<PaymentRegisterDiscountFlatAmountAmountOff, BuildError> {
        Ok(PaymentRegisterDiscountFlatAmountAmountOff {
            amount: self
                .amount
                .ok_or_else(|| BuildError::missing_field("amount"))?,
            currency: self
                .currency
                .ok_or_else(|| BuildError::missing_field("currency"))?,
        })
    }
}
