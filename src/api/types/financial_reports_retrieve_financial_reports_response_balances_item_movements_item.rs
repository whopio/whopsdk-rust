pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct RetrieveFinancialReportsResponseBalancesItemMovementsItem {
    /// Signed movement in USD. A savings movement uses the share price when it posted.
    #[serde(default)]
    pub amount: Money,
    /// Other balance in a move between balances. `null` for all other movements.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub counterpart_balance:
        Option<RetrieveFinancialReportsResponseBalancesItemMovementsItemCounterpartBalance>,
    /// Line category of the movement. `balance_transfer_in` and `balance_transfer_out` are moves between the account's balances. Both sides of a move show the amount that left the sending balance. The gain or loss on arrival is a separate movement on the receiving balance. It is `currency_conversion` between USD and USDT, and `swap` into or out of savings.
    #[serde(default)]
    pub line_category: String,
    /// Signed movement in the balance's currency. `savings_revaluation`, `currency_conversion` and `swap` have zero units.
    #[serde(default)]
    pub units: Money,
}

impl RetrieveFinancialReportsResponseBalancesItemMovementsItem {
    pub fn builder() -> RetrieveFinancialReportsResponseBalancesItemMovementsItemBuilder {
        <RetrieveFinancialReportsResponseBalancesItemMovementsItemBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct RetrieveFinancialReportsResponseBalancesItemMovementsItemBuilder {
    amount: Option<Money>,
    counterpart_balance:
        Option<RetrieveFinancialReportsResponseBalancesItemMovementsItemCounterpartBalance>,
    line_category: Option<String>,
    units: Option<Money>,
}

impl RetrieveFinancialReportsResponseBalancesItemMovementsItemBuilder {
    pub fn amount(mut self, value: Money) -> Self {
        self.amount = Some(value);
        self
    }

    pub fn counterpart_balance(
        mut self,
        value: RetrieveFinancialReportsResponseBalancesItemMovementsItemCounterpartBalance,
    ) -> Self {
        self.counterpart_balance = Some(value);
        self
    }

    pub fn line_category(mut self, value: impl Into<String>) -> Self {
        self.line_category = Some(value.into());
        self
    }

    pub fn units(mut self, value: Money) -> Self {
        self.units = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`RetrieveFinancialReportsResponseBalancesItemMovementsItem`].
    /// This method will fail if any of the following fields are not set:
    /// - [`amount`](RetrieveFinancialReportsResponseBalancesItemMovementsItemBuilder::amount)
    /// - [`line_category`](RetrieveFinancialReportsResponseBalancesItemMovementsItemBuilder::line_category)
    /// - [`units`](RetrieveFinancialReportsResponseBalancesItemMovementsItemBuilder::units)
    pub fn build(
        self,
    ) -> Result<RetrieveFinancialReportsResponseBalancesItemMovementsItem, BuildError> {
        Ok(RetrieveFinancialReportsResponseBalancesItemMovementsItem {
            amount: self
                .amount
                .ok_or_else(|| BuildError::missing_field("amount"))?,
            counterpart_balance: self.counterpart_balance,
            line_category: self
                .line_category
                .ok_or_else(|| BuildError::missing_field("line_category"))?,
            units: self
                .units
                .ok_or_else(|| BuildError::missing_field("units"))?,
        })
    }
}
