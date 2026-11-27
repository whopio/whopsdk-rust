pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct AccountBalanceBreakdown {
    /// Amount you can spend, send, or withdraw now, in native units, as a decimal string.
    #[serde(default)]
    pub available: String,
    /// The part of `pending` that has already settled and is waiting to move into the account's crypto wallet or Whop Card, where it becomes `available`. The move usually starts within the hour; while it runs, the amount is reported in `in_transit` instead. Money moved only to top up the account's retained minimum balance is not included. In native units, as a decimal string.
    #[serde(default)]
    pub finishing_settlement: String,
    /// Amount moving between the account's own destinations, such as a card top-up. In native units, as a decimal string.
    #[serde(default)]
    pub in_transit: String,
    /// Amount from recent payments still settling, in native units, as a decimal string.
    #[serde(default)]
    pub pending: String,
    #[serde(default)]
    pub pending_settlements: Vec<AccountBalanceSettlement>,
    /// Amount held for perpetual trading, at what the trading account is worth now, in native units, as a decimal string. It is not part of `available`.
    #[serde(default)]
    pub perps: String,
    /// Amount held back, in native units, as a decimal string. Retrieve the account's reserves for why it is held and when it unlocks.
    #[serde(default)]
    pub reserve: String,
}

impl AccountBalanceBreakdown {
    pub fn builder() -> AccountBalanceBreakdownBuilder {
        <AccountBalanceBreakdownBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct AccountBalanceBreakdownBuilder {
    available: Option<String>,
    finishing_settlement: Option<String>,
    in_transit: Option<String>,
    pending: Option<String>,
    pending_settlements: Option<Vec<AccountBalanceSettlement>>,
    perps: Option<String>,
    reserve: Option<String>,
}

impl AccountBalanceBreakdownBuilder {
    pub fn available(mut self, value: impl Into<String>) -> Self {
        self.available = Some(value.into());
        self
    }

    pub fn finishing_settlement(mut self, value: impl Into<String>) -> Self {
        self.finishing_settlement = Some(value.into());
        self
    }

    pub fn in_transit(mut self, value: impl Into<String>) -> Self {
        self.in_transit = Some(value.into());
        self
    }

    pub fn pending(mut self, value: impl Into<String>) -> Self {
        self.pending = Some(value.into());
        self
    }

    pub fn pending_settlements(mut self, value: Vec<AccountBalanceSettlement>) -> Self {
        self.pending_settlements = Some(value);
        self
    }

    pub fn perps(mut self, value: impl Into<String>) -> Self {
        self.perps = Some(value.into());
        self
    }

    pub fn reserve(mut self, value: impl Into<String>) -> Self {
        self.reserve = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`AccountBalanceBreakdown`].
    /// This method will fail if any of the following fields are not set:
    /// - [`available`](AccountBalanceBreakdownBuilder::available)
    /// - [`finishing_settlement`](AccountBalanceBreakdownBuilder::finishing_settlement)
    /// - [`in_transit`](AccountBalanceBreakdownBuilder::in_transit)
    /// - [`pending`](AccountBalanceBreakdownBuilder::pending)
    /// - [`pending_settlements`](AccountBalanceBreakdownBuilder::pending_settlements)
    /// - [`perps`](AccountBalanceBreakdownBuilder::perps)
    /// - [`reserve`](AccountBalanceBreakdownBuilder::reserve)
    pub fn build(self) -> Result<AccountBalanceBreakdown, BuildError> {
        Ok(AccountBalanceBreakdown {
            available: self
                .available
                .ok_or_else(|| BuildError::missing_field("available"))?,
            finishing_settlement: self
                .finishing_settlement
                .ok_or_else(|| BuildError::missing_field("finishing_settlement"))?,
            in_transit: self
                .in_transit
                .ok_or_else(|| BuildError::missing_field("in_transit"))?,
            pending: self
                .pending
                .ok_or_else(|| BuildError::missing_field("pending"))?,
            pending_settlements: self
                .pending_settlements
                .ok_or_else(|| BuildError::missing_field("pending_settlements"))?,
            perps: self
                .perps
                .ok_or_else(|| BuildError::missing_field("perps"))?,
            reserve: self
                .reserve
                .ok_or_else(|| BuildError::missing_field("reserve"))?,
        })
    }
}
