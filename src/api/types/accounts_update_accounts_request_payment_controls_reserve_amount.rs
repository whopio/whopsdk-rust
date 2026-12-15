pub use crate::prelude::*;

/// The total to hold in reserve now, in USD. Whop reserves or releases funds to reach it when it differs from the amount you set before. It doesn't change later: new payments still add the `percentage`. Takes the money object `GET` returns, and Whop ignores `decimals` and `display_decimals`.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct UpdateAccountsRequestPaymentControlsReserveAmount {
    /// The amount as a decimal string, such as `300.00`.
    #[serde(default)]
    pub amount: String,
    /// Only `usd`.
    pub currency: UpdateAccountsRequestPaymentControlsReserveAmountCurrency,
}

impl UpdateAccountsRequestPaymentControlsReserveAmount {
    pub fn builder() -> UpdateAccountsRequestPaymentControlsReserveAmountBuilder {
        <UpdateAccountsRequestPaymentControlsReserveAmountBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct UpdateAccountsRequestPaymentControlsReserveAmountBuilder {
    amount: Option<String>,
    currency: Option<UpdateAccountsRequestPaymentControlsReserveAmountCurrency>,
}

impl UpdateAccountsRequestPaymentControlsReserveAmountBuilder {
    pub fn amount(mut self, value: impl Into<String>) -> Self {
        self.amount = Some(value.into());
        self
    }

    pub fn currency(
        mut self,
        value: UpdateAccountsRequestPaymentControlsReserveAmountCurrency,
    ) -> Self {
        self.currency = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`UpdateAccountsRequestPaymentControlsReserveAmount`].
    /// This method will fail if any of the following fields are not set:
    /// - [`amount`](UpdateAccountsRequestPaymentControlsReserveAmountBuilder::amount)
    /// - [`currency`](UpdateAccountsRequestPaymentControlsReserveAmountBuilder::currency)
    pub fn build(self) -> Result<UpdateAccountsRequestPaymentControlsReserveAmount, BuildError> {
        Ok(UpdateAccountsRequestPaymentControlsReserveAmount {
            amount: self
                .amount
                .ok_or_else(|| BuildError::missing_field("amount"))?,
            currency: self
                .currency
                .ok_or_else(|| BuildError::missing_field("currency"))?,
        })
    }
}
