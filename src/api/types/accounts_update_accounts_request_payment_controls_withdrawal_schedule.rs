pub use crate::prelude::*;

/// How often the account's balance withdraws automatically, and to which payout method. A platform can set it on its subaccounts. Sending back the object from `GET` unchanged changes nothing.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct UpdateAccountsRequestPaymentControlsWithdrawalSchedule {
    /// Day the automatic withdrawal runs on. Required for `weekly`, from `0` (Sunday) to `6` (Saturday). Required for `monthly`, from `1` to `31`. Send it again when you change `frequency`. Whop ignores it for `daily` and `manual`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub day: Option<i64>,
    /// How often the balance withdraws automatically. `manual` turns automatic withdrawals off.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub frequency: Option<UpdateAccountsRequestPaymentControlsWithdrawalScheduleFrequency>,
    /// Read only. Whop ignores it when you send it.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub next_payout_date: Option<String>,
    /// Payout method ID, prefixed `potk_`, that automatic withdrawals pay out to. It must be one of the account's own payout methods. Required to turn automatic withdrawals on when the account has no payout method set for them. `null` keeps the current payout method.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub payout_method_id: Option<String>,
}

impl UpdateAccountsRequestPaymentControlsWithdrawalSchedule {
    pub fn builder() -> UpdateAccountsRequestPaymentControlsWithdrawalScheduleBuilder {
        <UpdateAccountsRequestPaymentControlsWithdrawalScheduleBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct UpdateAccountsRequestPaymentControlsWithdrawalScheduleBuilder {
    day: Option<i64>,
    frequency: Option<UpdateAccountsRequestPaymentControlsWithdrawalScheduleFrequency>,
    next_payout_date: Option<String>,
    payout_method_id: Option<String>,
}

impl UpdateAccountsRequestPaymentControlsWithdrawalScheduleBuilder {
    pub fn day(mut self, value: i64) -> Self {
        self.day = Some(value);
        self
    }

    pub fn frequency(
        mut self,
        value: UpdateAccountsRequestPaymentControlsWithdrawalScheduleFrequency,
    ) -> Self {
        self.frequency = Some(value);
        self
    }

    pub fn next_payout_date(mut self, value: impl Into<String>) -> Self {
        self.next_payout_date = Some(value.into());
        self
    }

    pub fn payout_method_id(mut self, value: impl Into<String>) -> Self {
        self.payout_method_id = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`UpdateAccountsRequestPaymentControlsWithdrawalSchedule`].
    pub fn build(
        self,
    ) -> Result<UpdateAccountsRequestPaymentControlsWithdrawalSchedule, BuildError> {
        Ok(UpdateAccountsRequestPaymentControlsWithdrawalSchedule {
            day: self.day,
            frequency: self.frequency,
            next_payout_date: self.next_payout_date,
            payout_method_id: self.payout_method_id,
        })
    }
}
