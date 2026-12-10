pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct AccountTaxValidation {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reason: Option<AccountTaxValidationReason>,
    pub status: AccountTaxValidationStatus,
}

impl AccountTaxValidation {
    pub fn builder() -> AccountTaxValidationBuilder {
        <AccountTaxValidationBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct AccountTaxValidationBuilder {
    reason: Option<AccountTaxValidationReason>,
    status: Option<AccountTaxValidationStatus>,
}

impl AccountTaxValidationBuilder {
    pub fn reason(mut self, value: AccountTaxValidationReason) -> Self {
        self.reason = Some(value);
        self
    }

    pub fn status(mut self, value: AccountTaxValidationStatus) -> Self {
        self.status = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`AccountTaxValidation`].
    /// This method will fail if any of the following fields are not set:
    /// - [`status`](AccountTaxValidationBuilder::status)
    pub fn build(self) -> Result<AccountTaxValidation, BuildError> {
        Ok(AccountTaxValidation {
            reason: self.reason,
            status: self
                .status
                .ok_or_else(|| BuildError::missing_field("status"))?,
        })
    }
}
