pub use crate::prelude::*;

/// Payment controls to change. Only `resolution_center_auto_refund`, `reserve` and `withdrawal_schedule` can change. Whop ignores the other fields, so you can send back the object from `GET`. `resolution_center_auto_refund` requires the `payment:resolution_center` and `company:balance:read` scopes. `reserve` requires `company:balance:read`. `withdrawal_schedule` requires `company:balance:read`, and `payout:account:update` to change it. Turning automatic withdrawals on, or changing them while on, also requires `payout:withdraw_funds`.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct UpdateAccountsRequestPaymentControls {
    /// Who sets the subaccount's reserve, and the reserve itself. Send `set_by` `platform` with `percentage` to take the reserve, or `set_by` `whop` to hand it back to Whop. Only the platform that covers this subaccount's negative balances can change it, with its API key. Sending back the object from `GET` unchanged, or without `set_by`, changes nothing. A reserve applies to payments from now on and doesn't release funds already in reserve.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reserve: Option<UpdateAccountsRequestPaymentControlsReserve>,
    /// Settings for automatic refunds of Resolution Center cases. Fields you leave out keep their value. A threshold change while `locked` is `true` returns a `403`. You can send back the object from `GET` unchanged.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub resolution_center_auto_refund:
        Option<UpdateAccountsRequestPaymentControlsResolutionCenterAutoRefund>,
    /// How often the account's balance withdraws automatically, and to which payout method. A platform can set it on its subaccounts. Sending back the object from `GET` unchanged changes nothing.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub withdrawal_schedule: Option<UpdateAccountsRequestPaymentControlsWithdrawalSchedule>,
}

impl UpdateAccountsRequestPaymentControls {
    pub fn builder() -> UpdateAccountsRequestPaymentControlsBuilder {
        <UpdateAccountsRequestPaymentControlsBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct UpdateAccountsRequestPaymentControlsBuilder {
    reserve: Option<UpdateAccountsRequestPaymentControlsReserve>,
    resolution_center_auto_refund:
        Option<UpdateAccountsRequestPaymentControlsResolutionCenterAutoRefund>,
    withdrawal_schedule: Option<UpdateAccountsRequestPaymentControlsWithdrawalSchedule>,
}

impl UpdateAccountsRequestPaymentControlsBuilder {
    pub fn reserve(mut self, value: UpdateAccountsRequestPaymentControlsReserve) -> Self {
        self.reserve = Some(value);
        self
    }

    pub fn resolution_center_auto_refund(
        mut self,
        value: UpdateAccountsRequestPaymentControlsResolutionCenterAutoRefund,
    ) -> Self {
        self.resolution_center_auto_refund = Some(value);
        self
    }

    pub fn withdrawal_schedule(
        mut self,
        value: UpdateAccountsRequestPaymentControlsWithdrawalSchedule,
    ) -> Self {
        self.withdrawal_schedule = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`UpdateAccountsRequestPaymentControls`].
    pub fn build(self) -> Result<UpdateAccountsRequestPaymentControls, BuildError> {
        Ok(UpdateAccountsRequestPaymentControls {
            reserve: self.reserve,
            resolution_center_auto_refund: self.resolution_center_auto_refund,
            withdrawal_schedule: self.withdrawal_schedule,
        })
    }
}
