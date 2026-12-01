pub use crate::prelude::*;

/// Savings shares and share prices behind the `savings_revaluation` rows. Present on USD `balance_activity` reports for one account when the account held or swapped savings shares in the period. Absent when the request filters by `line_types` or `direction`. To rebuild the `savings_revaluation` total, start with the closing shares times the closing price. Subtract the opening shares times the opening price and the `value_swapped_in` amount, then add the `value_swapped_out` amount.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct RetrieveFinancialReportsResponseSavings {
    /// USD price of one savings share at the end of the report, as a decimal string with six decimal places. `null` when the account held no shares then.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub closing_share_price: Option<String>,
    /// Savings shares the account held at the end of the report, as a decimal string.
    #[serde(default)]
    pub closing_shares: String,
    /// USD price of one savings share at the start of the report, as a decimal string with six decimal places. `null` when the account held no shares then.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub opening_share_price: Option<String>,
    /// Savings shares the account held at the start of the report, as a decimal string.
    #[serde(default)]
    pub opening_shares: String,
    /// Savings shares that swaps added during the report, as a decimal string.
    #[serde(default)]
    pub shares_swapped_in: String,
    /// Savings shares that swaps removed during the report, as a decimal string.
    #[serde(default)]
    pub shares_swapped_out: String,
    /// USD value of the shares that swaps added, to eight decimal places. Each swap uses the share price when the swap posted.
    #[serde(default)]
    pub value_swapped_in: Money,
    /// USD value of the shares that swaps removed, to eight decimal places. Each swap uses the share price when the swap posted.
    #[serde(default)]
    pub value_swapped_out: Money,
}

impl RetrieveFinancialReportsResponseSavings {
    pub fn builder() -> RetrieveFinancialReportsResponseSavingsBuilder {
        <RetrieveFinancialReportsResponseSavingsBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct RetrieveFinancialReportsResponseSavingsBuilder {
    closing_share_price: Option<String>,
    closing_shares: Option<String>,
    opening_share_price: Option<String>,
    opening_shares: Option<String>,
    shares_swapped_in: Option<String>,
    shares_swapped_out: Option<String>,
    value_swapped_in: Option<Money>,
    value_swapped_out: Option<Money>,
}

impl RetrieveFinancialReportsResponseSavingsBuilder {
    pub fn closing_share_price(mut self, value: impl Into<String>) -> Self {
        self.closing_share_price = Some(value.into());
        self
    }

    pub fn closing_shares(mut self, value: impl Into<String>) -> Self {
        self.closing_shares = Some(value.into());
        self
    }

    pub fn opening_share_price(mut self, value: impl Into<String>) -> Self {
        self.opening_share_price = Some(value.into());
        self
    }

    pub fn opening_shares(mut self, value: impl Into<String>) -> Self {
        self.opening_shares = Some(value.into());
        self
    }

    pub fn shares_swapped_in(mut self, value: impl Into<String>) -> Self {
        self.shares_swapped_in = Some(value.into());
        self
    }

    pub fn shares_swapped_out(mut self, value: impl Into<String>) -> Self {
        self.shares_swapped_out = Some(value.into());
        self
    }

    pub fn value_swapped_in(mut self, value: Money) -> Self {
        self.value_swapped_in = Some(value);
        self
    }

    pub fn value_swapped_out(mut self, value: Money) -> Self {
        self.value_swapped_out = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`RetrieveFinancialReportsResponseSavings`].
    /// This method will fail if any of the following fields are not set:
    /// - [`closing_shares`](RetrieveFinancialReportsResponseSavingsBuilder::closing_shares)
    /// - [`opening_shares`](RetrieveFinancialReportsResponseSavingsBuilder::opening_shares)
    /// - [`shares_swapped_in`](RetrieveFinancialReportsResponseSavingsBuilder::shares_swapped_in)
    /// - [`shares_swapped_out`](RetrieveFinancialReportsResponseSavingsBuilder::shares_swapped_out)
    /// - [`value_swapped_in`](RetrieveFinancialReportsResponseSavingsBuilder::value_swapped_in)
    /// - [`value_swapped_out`](RetrieveFinancialReportsResponseSavingsBuilder::value_swapped_out)
    pub fn build(self) -> Result<RetrieveFinancialReportsResponseSavings, BuildError> {
        Ok(RetrieveFinancialReportsResponseSavings {
            closing_share_price: self.closing_share_price,
            closing_shares: self
                .closing_shares
                .ok_or_else(|| BuildError::missing_field("closing_shares"))?,
            opening_share_price: self.opening_share_price,
            opening_shares: self
                .opening_shares
                .ok_or_else(|| BuildError::missing_field("opening_shares"))?,
            shares_swapped_in: self
                .shares_swapped_in
                .ok_or_else(|| BuildError::missing_field("shares_swapped_in"))?,
            shares_swapped_out: self
                .shares_swapped_out
                .ok_or_else(|| BuildError::missing_field("shares_swapped_out"))?,
            value_swapped_in: self
                .value_swapped_in
                .ok_or_else(|| BuildError::missing_field("value_swapped_in"))?,
            value_swapped_out: self
                .value_swapped_out
                .ok_or_else(|| BuildError::missing_field("value_swapped_out"))?,
        })
    }
}
