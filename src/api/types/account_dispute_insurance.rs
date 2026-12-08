pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct AccountDisputeInsurance {
    /// Whether the account is enrolled in dispute insurance. While it is, Whop sends the account's card payments to an insurer for fraud review.
    #[serde(default)]
    pub enrolled: bool,
    /// Whether fraud disputes on the account's payments are covered yet. `calibrating`: the insurer is learning the account's payments after it enrolled, so no fraud dispute is covered yet. `active`: a fraud dispute is covered when the insurer approved its payment. Whop moves the account from `calibrating` to `active`. `null` when the account is not enrolled.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub status: Option<AccountDisputeInsuranceStatus>,
}

impl AccountDisputeInsurance {
    pub fn builder() -> AccountDisputeInsuranceBuilder {
        <AccountDisputeInsuranceBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct AccountDisputeInsuranceBuilder {
    enrolled: Option<bool>,
    status: Option<AccountDisputeInsuranceStatus>,
}

impl AccountDisputeInsuranceBuilder {
    pub fn enrolled(mut self, value: bool) -> Self {
        self.enrolled = Some(value);
        self
    }

    pub fn status(mut self, value: AccountDisputeInsuranceStatus) -> Self {
        self.status = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`AccountDisputeInsurance`].
    /// This method will fail if any of the following fields are not set:
    /// - [`enrolled`](AccountDisputeInsuranceBuilder::enrolled)
    pub fn build(self) -> Result<AccountDisputeInsurance, BuildError> {
        Ok(AccountDisputeInsurance {
            enrolled: self
                .enrolled
                .ok_or_else(|| BuildError::missing_field("enrolled"))?,
            status: self.status,
        })
    }
}
