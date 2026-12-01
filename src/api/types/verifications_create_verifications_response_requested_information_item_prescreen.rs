pub use crate::prelude::*;

/// How likely review is to accept the answer sent for this item. Present only in the response to an Update Verification request with `prescreen` set to `true`.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct CreateVerificationsResponseRequestedInformationItemPrescreen {
    /// How likely review is to accept the answer. `low` means review will probably refuse it.
    pub approval_likelihood:
        CreateVerificationsResponseRequestedInformationItemPrescreenApprovalLikelihood,
    /// Why the answer got this likelihood, and what to change before you submit it.
    #[serde(default)]
    pub description: String,
}

impl CreateVerificationsResponseRequestedInformationItemPrescreen {
    pub fn builder() -> CreateVerificationsResponseRequestedInformationItemPrescreenBuilder {
        <CreateVerificationsResponseRequestedInformationItemPrescreenBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct CreateVerificationsResponseRequestedInformationItemPrescreenBuilder {
    approval_likelihood:
        Option<CreateVerificationsResponseRequestedInformationItemPrescreenApprovalLikelihood>,
    description: Option<String>,
}

impl CreateVerificationsResponseRequestedInformationItemPrescreenBuilder {
    pub fn approval_likelihood(
        mut self,
        value: CreateVerificationsResponseRequestedInformationItemPrescreenApprovalLikelihood,
    ) -> Self {
        self.approval_likelihood = Some(value);
        self
    }

    pub fn description(mut self, value: impl Into<String>) -> Self {
        self.description = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`CreateVerificationsResponseRequestedInformationItemPrescreen`].
    /// This method will fail if any of the following fields are not set:
    /// - [`approval_likelihood`](CreateVerificationsResponseRequestedInformationItemPrescreenBuilder::approval_likelihood)
    /// - [`description`](CreateVerificationsResponseRequestedInformationItemPrescreenBuilder::description)
    pub fn build(
        self,
    ) -> Result<CreateVerificationsResponseRequestedInformationItemPrescreen, BuildError> {
        Ok(
            CreateVerificationsResponseRequestedInformationItemPrescreen {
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
