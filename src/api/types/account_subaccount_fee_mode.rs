pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct AccountSubaccountFeeMode {
    /// Whether the caller can change the mode through `PATCH`. True for the platform's team holding the `company:update_child_fees` scope, while a change is available.
    #[serde(default)]
    pub adjustable: bool,
    #[serde(default)]
    pub available_modes: Vec<AccountSubaccountFeeModeAvailableModesItem>,
    /// How this account charges its subaccounts. `inherit` charges subaccounts this account's rates. `subaccount_rates` charges subaccounts their own rates. `subaccount_rates_collect_difference` charges subaccounts their own rates. With `subaccount_rates_collect_difference`, this account receives the amount above its own rate.
    pub mode: AccountSubaccountFeeModeMode,
    /// Why the caller cannot change the mode, or `null` when `adjustable`. `requires_whop` means that only Whop can make the next change.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub unadjustable_reason: Option<AccountSubaccountFeeModeUnadjustableReason>,
}

impl AccountSubaccountFeeMode {
    pub fn builder() -> AccountSubaccountFeeModeBuilder {
        <AccountSubaccountFeeModeBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct AccountSubaccountFeeModeBuilder {
    adjustable: Option<bool>,
    available_modes: Option<Vec<AccountSubaccountFeeModeAvailableModesItem>>,
    mode: Option<AccountSubaccountFeeModeMode>,
    unadjustable_reason: Option<AccountSubaccountFeeModeUnadjustableReason>,
}

impl AccountSubaccountFeeModeBuilder {
    pub fn adjustable(mut self, value: bool) -> Self {
        self.adjustable = Some(value);
        self
    }

    pub fn available_modes(
        mut self,
        value: Vec<AccountSubaccountFeeModeAvailableModesItem>,
    ) -> Self {
        self.available_modes = Some(value);
        self
    }

    pub fn mode(mut self, value: AccountSubaccountFeeModeMode) -> Self {
        self.mode = Some(value);
        self
    }

    pub fn unadjustable_reason(
        mut self,
        value: AccountSubaccountFeeModeUnadjustableReason,
    ) -> Self {
        self.unadjustable_reason = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`AccountSubaccountFeeMode`].
    /// This method will fail if any of the following fields are not set:
    /// - [`adjustable`](AccountSubaccountFeeModeBuilder::adjustable)
    /// - [`available_modes`](AccountSubaccountFeeModeBuilder::available_modes)
    /// - [`mode`](AccountSubaccountFeeModeBuilder::mode)
    pub fn build(self) -> Result<AccountSubaccountFeeMode, BuildError> {
        Ok(AccountSubaccountFeeMode {
            adjustable: self
                .adjustable
                .ok_or_else(|| BuildError::missing_field("adjustable"))?,
            available_modes: self
                .available_modes
                .ok_or_else(|| BuildError::missing_field("available_modes"))?,
            mode: self.mode.ok_or_else(|| BuildError::missing_field("mode"))?,
            unadjustable_reason: self.unadjustable_reason,
        })
    }
}
