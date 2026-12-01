pub use crate::prelude::*;

/// How likely review is to accept the answer sent for this item. Present only in the response to an Update Verification request with `prescreen` set to `true`.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct ListVerificationsResponseDataItemRequestedInformationItemPrescreen {
    /// How likely review is to accept the answer. `low` means review will probably refuse it.
    pub approval_likelihood:
        ListVerificationsResponseDataItemRequestedInformationItemPrescreenApprovalLikelihood,
    /// Why the answer got this likelihood, and what to change before you submit it.
    #[serde(default)]
    pub description: String,
}

impl ListVerificationsResponseDataItemRequestedInformationItemPrescreen {
    pub fn builder() -> ListVerificationsResponseDataItemRequestedInformationItemPrescreenBuilder {
        <ListVerificationsResponseDataItemRequestedInformationItemPrescreenBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct ListVerificationsResponseDataItemRequestedInformationItemPrescreenBuilder {
    approval_likelihood: Option<
        ListVerificationsResponseDataItemRequestedInformationItemPrescreenApprovalLikelihood,
    >,
    description: Option<String>,
}

impl ListVerificationsResponseDataItemRequestedInformationItemPrescreenBuilder {
    pub fn approval_likelihood(
        mut self,
        value: ListVerificationsResponseDataItemRequestedInformationItemPrescreenApprovalLikelihood,
    ) -> Self {
        self.approval_likelihood = Some(value);
        self
    }

    pub fn description(mut self, value: impl Into<String>) -> Self {
        self.description = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`ListVerificationsResponseDataItemRequestedInformationItemPrescreen`].
    /// This method will fail if any of the following fields are not set:
    /// - [`approval_likelihood`](ListVerificationsResponseDataItemRequestedInformationItemPrescreenBuilder::approval_likelihood)
    /// - [`description`](ListVerificationsResponseDataItemRequestedInformationItemPrescreenBuilder::description)
    pub fn build(
        self,
    ) -> Result<ListVerificationsResponseDataItemRequestedInformationItemPrescreen, BuildError>
    {
        Ok(
            ListVerificationsResponseDataItemRequestedInformationItemPrescreen {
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
