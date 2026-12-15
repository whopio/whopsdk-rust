pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct AccountReserveControl {
    /// The total the platform asked this subaccount to hold in reserve, in USD. `null` unless `set_by` is `platform` and the platform set an amount. The amount held now is on `GET /accounts/{id}/reserves`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub amount: Option<Money>,
    /// Number of days reserved funds are held before release.
    #[serde(default)]
    pub hold_period_days: i64,
    /// Percentage of incoming payment volume held in reserve. `null` when no reserve is applied.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers::option")]
    pub percentage: Option<f64>,
    /// Who sets this reserve. `whop` when Whop sets it. `platform` when the platform that covers this subaccount's negative balances set it with `PATCH /accounts/{id}`. Whop then leaves it alone. It goes back to Whop when the platform sends `whop`, Whop stops the cover, or Whop staff set another reserve.
    pub set_by: AccountReserveControlSetBy,
}

impl AccountReserveControl {
    pub fn builder() -> AccountReserveControlBuilder {
        <AccountReserveControlBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct AccountReserveControlBuilder {
    amount: Option<Money>,
    hold_period_days: Option<i64>,
    percentage: Option<f64>,
    set_by: Option<AccountReserveControlSetBy>,
}

impl AccountReserveControlBuilder {
    pub fn amount(mut self, value: Money) -> Self {
        self.amount = Some(value);
        self
    }

    pub fn hold_period_days(mut self, value: i64) -> Self {
        self.hold_period_days = Some(value);
        self
    }

    pub fn percentage(mut self, value: f64) -> Self {
        self.percentage = Some(value);
        self
    }

    pub fn set_by(mut self, value: AccountReserveControlSetBy) -> Self {
        self.set_by = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`AccountReserveControl`].
    /// This method will fail if any of the following fields are not set:
    /// - [`hold_period_days`](AccountReserveControlBuilder::hold_period_days)
    /// - [`set_by`](AccountReserveControlBuilder::set_by)
    pub fn build(self) -> Result<AccountReserveControl, BuildError> {
        Ok(AccountReserveControl {
            amount: self.amount,
            hold_period_days: self
                .hold_period_days
                .ok_or_else(|| BuildError::missing_field("hold_period_days"))?,
            percentage: self.percentage,
            set_by: self
                .set_by
                .ok_or_else(|| BuildError::missing_field("set_by"))?,
        })
    }
}
