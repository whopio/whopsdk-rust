pub use crate::prelude::*;

/// Who sets the subaccount's reserve, and the reserve itself. Send `set_by` `platform` with `percentage` to take the reserve, or `set_by` `whop` to hand it back to Whop. Only the platform that covers this subaccount's negative balances can change it, with its API key. Sending back the object from `GET` unchanged, or without `set_by`, changes nothing. A reserve applies to payments from now on and doesn't release funds already in reserve.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct UpdateAccountsRequestPaymentControlsReserve {
    /// The total to hold in reserve now, in USD. Whop reserves or releases funds to reach it when it differs from the amount you set before. It doesn't change later: new payments still add the `percentage`. Takes the money object `GET` returns, and Whop ignores `decimals` and `display_decimals`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub amount: Option<UpdateAccountsRequestPaymentControlsReserveAmount>,
    /// How many days each reserved amount is held before it is released, from `1` to `365`. Required when `percentage` is above `0`. Left out, the current hold period stays.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub hold_period_days: Option<i64>,
    /// The percentage of each payment held in reserve, from `0` to `100`, with at most one decimal place. `0` or `null` holds no reserve. Left out, the current percentage stays.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub percentage: Option<f64>,
    /// `platform` to set the reserve yourself. `whop` to let Whop set it again. With `whop`, Whop ignores `percentage` and `hold_period_days`.
    pub set_by: UpdateAccountsRequestPaymentControlsReserveSetBy,
}

impl UpdateAccountsRequestPaymentControlsReserve {
    pub fn builder() -> UpdateAccountsRequestPaymentControlsReserveBuilder {
        <UpdateAccountsRequestPaymentControlsReserveBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct UpdateAccountsRequestPaymentControlsReserveBuilder {
    amount: Option<UpdateAccountsRequestPaymentControlsReserveAmount>,
    hold_period_days: Option<i64>,
    percentage: Option<f64>,
    set_by: Option<UpdateAccountsRequestPaymentControlsReserveSetBy>,
}

impl UpdateAccountsRequestPaymentControlsReserveBuilder {
    pub fn amount(mut self, value: UpdateAccountsRequestPaymentControlsReserveAmount) -> Self {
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

    pub fn set_by(mut self, value: UpdateAccountsRequestPaymentControlsReserveSetBy) -> Self {
        self.set_by = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`UpdateAccountsRequestPaymentControlsReserve`].
    /// This method will fail if any of the following fields are not set:
    /// - [`set_by`](UpdateAccountsRequestPaymentControlsReserveBuilder::set_by)
    pub fn build(self) -> Result<UpdateAccountsRequestPaymentControlsReserve, BuildError> {
        Ok(UpdateAccountsRequestPaymentControlsReserve {
            amount: self.amount,
            hold_period_days: self.hold_period_days,
            percentage: self.percentage,
            set_by: self
                .set_by
                .ok_or_else(|| BuildError::missing_field("set_by"))?,
        })
    }
}
