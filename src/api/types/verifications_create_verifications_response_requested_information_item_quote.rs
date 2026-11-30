pub use crate::prelude::*;

/// How likely review is to accept the answer sent for this item. Present only in the response to an Update Verification request with `quote` set to `true`.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct CreateVerificationsResponseRequestedInformationItemQuote {
    /// How likely review is to accept the answer. `low` means review will probably refuse it.
    pub approval_likelihood:
        CreateVerificationsResponseRequestedInformationItemQuoteApprovalLikelihood,
    /// Why the answer got this likelihood, and what to change before you submit it.
    #[serde(default)]
    pub description: String,
}

impl CreateVerificationsResponseRequestedInformationItemQuote {
    pub fn builder() -> CreateVerificationsResponseRequestedInformationItemQuoteBuilder {
        <CreateVerificationsResponseRequestedInformationItemQuoteBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct CreateVerificationsResponseRequestedInformationItemQuoteBuilder {
    approval_likelihood:
        Option<CreateVerificationsResponseRequestedInformationItemQuoteApprovalLikelihood>,
    description: Option<String>,
}

impl CreateVerificationsResponseRequestedInformationItemQuoteBuilder {
    pub fn approval_likelihood(
        mut self,
        value: CreateVerificationsResponseRequestedInformationItemQuoteApprovalLikelihood,
    ) -> Self {
        self.approval_likelihood = Some(value);
        self
    }

    pub fn description(mut self, value: impl Into<String>) -> Self {
        self.description = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`CreateVerificationsResponseRequestedInformationItemQuote`].
    /// This method will fail if any of the following fields are not set:
    /// - [`approval_likelihood`](CreateVerificationsResponseRequestedInformationItemQuoteBuilder::approval_likelihood)
    /// - [`description`](CreateVerificationsResponseRequestedInformationItemQuoteBuilder::description)
    pub fn build(
        self,
    ) -> Result<CreateVerificationsResponseRequestedInformationItemQuote, BuildError> {
        Ok(CreateVerificationsResponseRequestedInformationItemQuote {
            approval_likelihood: self
                .approval_likelihood
                .ok_or_else(|| BuildError::missing_field("approval_likelihood"))?,
            description: self
                .description
                .ok_or_else(|| BuildError::missing_field("description"))?,
        })
    }
}
