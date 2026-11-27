pub use crate::prelude::*;

/// Changes how this account charges its subaccounts. Only an account without a parent account can set it. An account can change `inherit` to either other mode. It can change `subaccount_rates_collect_difference` to `subaccount_rates`. Whop must make other changes.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct UpdateFeesRequestSubaccountFeeMode {
    /// How this account charges its subaccounts. `inherit` charges subaccounts this account's rates. `subaccount_rates` charges subaccounts their own rates. `subaccount_rates_collect_difference` charges subaccounts their own rates. With `subaccount_rates_collect_difference`, this account receives the amount above its own rate.
    pub mode: UpdateFeesRequestSubaccountFeeModeMode,
}

impl UpdateFeesRequestSubaccountFeeMode {
    pub fn builder() -> UpdateFeesRequestSubaccountFeeModeBuilder {
        <UpdateFeesRequestSubaccountFeeModeBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct UpdateFeesRequestSubaccountFeeModeBuilder {
    mode: Option<UpdateFeesRequestSubaccountFeeModeMode>,
}

impl UpdateFeesRequestSubaccountFeeModeBuilder {
    pub fn mode(mut self, value: UpdateFeesRequestSubaccountFeeModeMode) -> Self {
        self.mode = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`UpdateFeesRequestSubaccountFeeMode`].
    /// This method will fail if any of the following fields are not set:
    /// - [`mode`](UpdateFeesRequestSubaccountFeeModeBuilder::mode)
    pub fn build(self) -> Result<UpdateFeesRequestSubaccountFeeMode, BuildError> {
        Ok(UpdateFeesRequestSubaccountFeeMode {
            mode: self.mode.ok_or_else(|| BuildError::missing_field("mode"))?,
        })
    }
}
