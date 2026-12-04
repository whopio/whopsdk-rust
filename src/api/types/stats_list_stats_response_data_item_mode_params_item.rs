pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct ListStatsResponseDataItemModeParamsItem {
    /// Value of `mode`.
    pub mode: ListStatsResponseDataItemModeParamsItemMode,
    /// Params that name the account or user whose figures a read in the mode covers. Empty when the mode takes no account. Pass one of them, unless the credential acts for one account. `account_ids` takes 1 to 50 accounts.
    #[serde(default)]
    pub params: Vec<ListStatsResponseDataItemModeParamsItemParamsItem>,
}

impl ListStatsResponseDataItemModeParamsItem {
    pub fn builder() -> ListStatsResponseDataItemModeParamsItemBuilder {
        <ListStatsResponseDataItemModeParamsItemBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct ListStatsResponseDataItemModeParamsItemBuilder {
    mode: Option<ListStatsResponseDataItemModeParamsItemMode>,
    params: Option<Vec<ListStatsResponseDataItemModeParamsItemParamsItem>>,
}

impl ListStatsResponseDataItemModeParamsItemBuilder {
    pub fn mode(mut self, value: ListStatsResponseDataItemModeParamsItemMode) -> Self {
        self.mode = Some(value);
        self
    }

    pub fn params(mut self, value: Vec<ListStatsResponseDataItemModeParamsItemParamsItem>) -> Self {
        self.params = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`ListStatsResponseDataItemModeParamsItem`].
    /// This method will fail if any of the following fields are not set:
    /// - [`mode`](ListStatsResponseDataItemModeParamsItemBuilder::mode)
    /// - [`params`](ListStatsResponseDataItemModeParamsItemBuilder::params)
    pub fn build(self) -> Result<ListStatsResponseDataItemModeParamsItem, BuildError> {
        Ok(ListStatsResponseDataItemModeParamsItem {
            mode: self.mode.ok_or_else(|| BuildError::missing_field("mode"))?,
            params: self
                .params
                .ok_or_else(|| BuildError::missing_field("params"))?,
        })
    }
}
