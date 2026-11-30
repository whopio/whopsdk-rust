pub use crate::prelude::*;

/// How likely review is to accept the answer sent for this item. Present only in the response to an Update Verification request with `quote` set to `true`.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct ListVerificationsResponseDataItemRequestedInformationItemQuote {
    /// How likely review is to accept the answer. `low` means review will probably refuse it.
    pub approval_likelihood:
        ListVerificationsResponseDataItemRequestedInformationItemQuoteApprovalLikelihood,
    /// Why the answer got this likelihood, and what to change before you submit it.
    #[serde(default)]
    pub description: String,
}

impl ListVerificationsResponseDataItemRequestedInformationItemQuote {
    pub fn builder() -> ListVerificationsResponseDataItemRequestedInformationItemQuoteBuilder {
        <ListVerificationsResponseDataItemRequestedInformationItemQuoteBuilder as Default>::default(
        )
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct ListVerificationsResponseDataItemRequestedInformationItemQuoteBuilder {
    approval_likelihood:
        Option<ListVerificationsResponseDataItemRequestedInformationItemQuoteApprovalLikelihood>,
    description: Option<String>,
}

impl ListVerificationsResponseDataItemRequestedInformationItemQuoteBuilder {
    pub fn approval_likelihood(
        mut self,
        value: ListVerificationsResponseDataItemRequestedInformationItemQuoteApprovalLikelihood,
    ) -> Self {
        self.approval_likelihood = Some(value);
        self
    }

    pub fn description(mut self, value: impl Into<String>) -> Self {
        self.description = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`ListVerificationsResponseDataItemRequestedInformationItemQuote`].
    /// This method will fail if any of the following fields are not set:
    /// - [`approval_likelihood`](ListVerificationsResponseDataItemRequestedInformationItemQuoteBuilder::approval_likelihood)
    /// - [`description`](ListVerificationsResponseDataItemRequestedInformationItemQuoteBuilder::description)
    pub fn build(
        self,
    ) -> Result<ListVerificationsResponseDataItemRequestedInformationItemQuote, BuildError> {
        Ok(
            ListVerificationsResponseDataItemRequestedInformationItemQuote {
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
