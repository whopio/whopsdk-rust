pub use crate::prelude::*;

/// The account's dispute insurance. Not available to all accounts yet. Requires the `payment:dispute` scope on your API key.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct UpdatePreferencesRequestDisputeInsurance {
    /// Set it to `true` to enroll the account in dispute insurance and accept the dispute insurance fee on each payment. Whop then sends the account's card payments to an insurer for fraud review. Whop also describes the business to the insurer from what it already knows. Set it to `false` to leave.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub enrolled: Option<bool>,
}

impl UpdatePreferencesRequestDisputeInsurance {
    pub fn builder() -> UpdatePreferencesRequestDisputeInsuranceBuilder {
        <UpdatePreferencesRequestDisputeInsuranceBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct UpdatePreferencesRequestDisputeInsuranceBuilder {
    enrolled: Option<bool>,
}

impl UpdatePreferencesRequestDisputeInsuranceBuilder {
    pub fn enrolled(mut self, value: bool) -> Self {
        self.enrolled = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`UpdatePreferencesRequestDisputeInsurance`].
    pub fn build(self) -> Result<UpdatePreferencesRequestDisputeInsurance, BuildError> {
        Ok(UpdatePreferencesRequestDisputeInsurance {
            enrolled: self.enrolled,
        })
    }
}
