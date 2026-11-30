pub use crate::prelude::*;

/// How likely review is to accept the answer sent for this item. Present only in the response to an Update Verification request with `quote` set to `true`.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct UpdateVerificationsResponseRequestedInformationItemQuote {
    /// How likely review is to accept the answer. `low` means review will probably refuse it.
    pub approval_likelihood:
        UpdateVerificationsResponseRequestedInformationItemQuoteApprovalLikelihood,
    /// Why the answer got this likelihood, and what to change before you submit it.
    #[serde(default)]
    pub description: String,
}

impl UpdateVerificationsResponseRequestedInformationItemQuote {
    pub fn builder() -> UpdateVerificationsResponseRequestedInformationItemQuoteBuilder {
        <UpdateVerificationsResponseRequestedInformationItemQuoteBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct UpdateVerificationsResponseRequestedInformationItemQuoteBuilder {
    approval_likelihood:
        Option<UpdateVerificationsResponseRequestedInformationItemQuoteApprovalLikelihood>,
    description: Option<String>,
}

impl UpdateVerificationsResponseRequestedInformationItemQuoteBuilder {
    pub fn approval_likelihood(
        mut self,
        value: UpdateVerificationsResponseRequestedInformationItemQuoteApprovalLikelihood,
    ) -> Self {
        self.approval_likelihood = Some(value);
        self
    }

    pub fn description(mut self, value: impl Into<String>) -> Self {
        self.description = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`UpdateVerificationsResponseRequestedInformationItemQuote`].
    /// This method will fail if any of the following fields are not set:
    /// - [`approval_likelihood`](UpdateVerificationsResponseRequestedInformationItemQuoteBuilder::approval_likelihood)
    /// - [`description`](UpdateVerificationsResponseRequestedInformationItemQuoteBuilder::description)
    pub fn build(
        self,
    ) -> Result<UpdateVerificationsResponseRequestedInformationItemQuote, BuildError> {
        Ok(UpdateVerificationsResponseRequestedInformationItemQuote {
            approval_likelihood: self
                .approval_likelihood
                .ok_or_else(|| BuildError::missing_field("approval_likelihood"))?,
            description: self
                .description
                .ok_or_else(|| BuildError::missing_field("description"))?,
        })
    }
}
