pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct RetrieveFinancialReportsResponseBalancesItem {
    /// Name of the balance. `treasury` holds USDT, `savings` holds whopUSD shares, and `card_collateral` funds the card.
    pub balance: RetrieveFinancialReportsResponseBalancesItemBalance,
    /// Value of the balance at the end of the report, in USD. Savings shares use the share price at that time.
    #[serde(default)]
    pub closing_balance: Money,
    /// Units in the balance at the end of the report, in the balance's currency.
    #[serde(default)]
    pub closing_units: Money,
    /// Currency code of the units in the balance. `whop_usd` units are savings shares.
    #[serde(default)]
    pub currency: String,
    /// Money that came into or went out of the balance during the report. Each item adds up one category in one direction.
    #[serde(default)]
    pub movements: Vec<RetrieveFinancialReportsResponseBalancesItemMovementsItem>,
    /// Value of the balance at the start of the report, in USD. Savings shares use the share price at that time.
    #[serde(default)]
    pub opening_balance: Money,
    /// Units in the balance at the start of the report, in the balance's currency.
    #[serde(default)]
    pub opening_units: Money,
}

impl RetrieveFinancialReportsResponseBalancesItem {
    pub fn builder() -> RetrieveFinancialReportsResponseBalancesItemBuilder {
        <RetrieveFinancialReportsResponseBalancesItemBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct RetrieveFinancialReportsResponseBalancesItemBuilder {
    balance: Option<RetrieveFinancialReportsResponseBalancesItemBalance>,
    closing_balance: Option<Money>,
    closing_units: Option<Money>,
    currency: Option<String>,
    movements: Option<Vec<RetrieveFinancialReportsResponseBalancesItemMovementsItem>>,
    opening_balance: Option<Money>,
    opening_units: Option<Money>,
}

impl RetrieveFinancialReportsResponseBalancesItemBuilder {
    pub fn balance(mut self, value: RetrieveFinancialReportsResponseBalancesItemBalance) -> Self {
        self.balance = Some(value);
        self
    }

    pub fn closing_balance(mut self, value: Money) -> Self {
        self.closing_balance = Some(value);
        self
    }

    pub fn closing_units(mut self, value: Money) -> Self {
        self.closing_units = Some(value);
        self
    }

    pub fn currency(mut self, value: impl Into<String>) -> Self {
        self.currency = Some(value.into());
        self
    }

    pub fn movements(
        mut self,
        value: Vec<RetrieveFinancialReportsResponseBalancesItemMovementsItem>,
    ) -> Self {
        self.movements = Some(value);
        self
    }

    pub fn opening_balance(mut self, value: Money) -> Self {
        self.opening_balance = Some(value);
        self
    }

    pub fn opening_units(mut self, value: Money) -> Self {
        self.opening_units = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`RetrieveFinancialReportsResponseBalancesItem`].
    /// This method will fail if any of the following fields are not set:
    /// - [`balance`](RetrieveFinancialReportsResponseBalancesItemBuilder::balance)
    /// - [`closing_balance`](RetrieveFinancialReportsResponseBalancesItemBuilder::closing_balance)
    /// - [`closing_units`](RetrieveFinancialReportsResponseBalancesItemBuilder::closing_units)
    /// - [`currency`](RetrieveFinancialReportsResponseBalancesItemBuilder::currency)
    /// - [`movements`](RetrieveFinancialReportsResponseBalancesItemBuilder::movements)
    /// - [`opening_balance`](RetrieveFinancialReportsResponseBalancesItemBuilder::opening_balance)
    /// - [`opening_units`](RetrieveFinancialReportsResponseBalancesItemBuilder::opening_units)
    pub fn build(self) -> Result<RetrieveFinancialReportsResponseBalancesItem, BuildError> {
        Ok(RetrieveFinancialReportsResponseBalancesItem {
            balance: self
                .balance
                .ok_or_else(|| BuildError::missing_field("balance"))?,
            closing_balance: self
                .closing_balance
                .ok_or_else(|| BuildError::missing_field("closing_balance"))?,
            closing_units: self
                .closing_units
                .ok_or_else(|| BuildError::missing_field("closing_units"))?,
            currency: self
                .currency
                .ok_or_else(|| BuildError::missing_field("currency"))?,
            movements: self
                .movements
                .ok_or_else(|| BuildError::missing_field("movements"))?,
            opening_balance: self
                .opening_balance
                .ok_or_else(|| BuildError::missing_field("opening_balance"))?,
            opening_units: self
                .opening_units
                .ok_or_else(|| BuildError::missing_field("opening_units"))?,
        })
    }
}
