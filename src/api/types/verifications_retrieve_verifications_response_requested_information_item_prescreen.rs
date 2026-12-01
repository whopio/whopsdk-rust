pub use crate::prelude::*;

/// How likely review is to accept the answer sent for this item. Present only in the response to an Update Verification request with `prescreen` set to `true`.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct RetrieveVerificationsResponseRequestedInformationItemPrescreen {
    /// How likely review is to accept the answer. `low` means review will probably refuse it.
    pub approval_likelihood:
        RetrieveVerificationsResponseRequestedInformationItemPrescreenApprovalLikelihood,
    /// Why the answer got this likelihood, and what to change before you submit it.
    #[serde(default)]
    pub description: String,
}

impl RetrieveVerificationsResponseRequestedInformationItemPrescreen {
    pub fn builder() -> RetrieveVerificationsResponseRequestedInformationItemPrescreenBuilder {
        <RetrieveVerificationsResponseRequestedInformationItemPrescreenBuilder as Default>::default(
        )
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct RetrieveVerificationsResponseRequestedInformationItemPrescreenBuilder {
    approval_likelihood:
        Option<RetrieveVerificationsResponseRequestedInformationItemPrescreenApprovalLikelihood>,
    description: Option<String>,
}

impl RetrieveVerificationsResponseRequestedInformationItemPrescreenBuilder {
    pub fn approval_likelihood(
        mut self,
        value: RetrieveVerificationsResponseRequestedInformationItemPrescreenApprovalLikelihood,
    ) -> Self {
        self.approval_likelihood = Some(value);
        self
    }

    pub fn description(mut self, value: impl Into<String>) -> Self {
        self.description = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`RetrieveVerificationsResponseRequestedInformationItemPrescreen`].
    /// This method will fail if any of the following fields are not set:
    /// - [`approval_likelihood`](RetrieveVerificationsResponseRequestedInformationItemPrescreenBuilder::approval_likelihood)
    /// - [`description`](RetrieveVerificationsResponseRequestedInformationItemPrescreenBuilder::description)
    pub fn build(
        self,
    ) -> Result<RetrieveVerificationsResponseRequestedInformationItemPrescreen, BuildError> {
        Ok(
            RetrieveVerificationsResponseRequestedInformationItemPrescreen {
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
