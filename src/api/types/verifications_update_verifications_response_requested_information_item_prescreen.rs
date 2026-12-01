pub use crate::prelude::*;

/// How likely review is to accept the answer sent for this item. Present only in the response to an Update Verification request with `prescreen` set to `true`.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct UpdateVerificationsResponseRequestedInformationItemPrescreen {
    /// How likely review is to accept the answer. `low` means review will probably refuse it.
    pub approval_likelihood:
        UpdateVerificationsResponseRequestedInformationItemPrescreenApprovalLikelihood,
    /// Why the answer got this likelihood, and what to change before you submit it.
    #[serde(default)]
    pub description: String,
}

impl UpdateVerificationsResponseRequestedInformationItemPrescreen {
    pub fn builder() -> UpdateVerificationsResponseRequestedInformationItemPrescreenBuilder {
        <UpdateVerificationsResponseRequestedInformationItemPrescreenBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct UpdateVerificationsResponseRequestedInformationItemPrescreenBuilder {
    approval_likelihood:
        Option<UpdateVerificationsResponseRequestedInformationItemPrescreenApprovalLikelihood>,
    description: Option<String>,
}

impl UpdateVerificationsResponseRequestedInformationItemPrescreenBuilder {
    pub fn approval_likelihood(
        mut self,
        value: UpdateVerificationsResponseRequestedInformationItemPrescreenApprovalLikelihood,
    ) -> Self {
        self.approval_likelihood = Some(value);
        self
    }

    pub fn description(mut self, value: impl Into<String>) -> Self {
        self.description = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`UpdateVerificationsResponseRequestedInformationItemPrescreen`].
    /// This method will fail if any of the following fields are not set:
    /// - [`approval_likelihood`](UpdateVerificationsResponseRequestedInformationItemPrescreenBuilder::approval_likelihood)
    /// - [`description`](UpdateVerificationsResponseRequestedInformationItemPrescreenBuilder::description)
    pub fn build(
        self,
    ) -> Result<UpdateVerificationsResponseRequestedInformationItemPrescreen, BuildError> {
        Ok(
            UpdateVerificationsResponseRequestedInformationItemPrescreen {
                approval_likelihood: self
                    .approval_likelihood
                    .ok_or_else(|| BuildError::missing_field("approval_likelihood"))?,
                description: self
                    .description
                    .ok_or_else(|| BuildError::missing_field("description"))?,
            },
        )
    }
}
