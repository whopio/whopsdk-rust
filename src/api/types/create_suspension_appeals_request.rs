pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct CreateSuspensionAppealsRequest {
    /// Direct subaccount ID, prefixed biz_. Required for platform API keys. Whop sessions may omit it for a personal appeal.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub account_id: Option<String>,
    #[serde(default)]
    pub suspension_appeal_submission: CreateSuspensionAppealsRequestSuspensionAppealSubmission,
}

impl CreateSuspensionAppealsRequest {
    pub fn builder() -> CreateSuspensionAppealsRequestBuilder {
        <CreateSuspensionAppealsRequestBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct CreateSuspensionAppealsRequestBuilder {
    account_id: Option<String>,
    suspension_appeal_submission: Option<CreateSuspensionAppealsRequestSuspensionAppealSubmission>,
}

impl CreateSuspensionAppealsRequestBuilder {
    pub fn account_id(mut self, value: impl Into<String>) -> Self {
        self.account_id = Some(value.into());
        self
    }

    pub fn suspension_appeal_submission(
        mut self,
        value: CreateSuspensionAppealsRequestSuspensionAppealSubmission,
    ) -> Self {
        self.suspension_appeal_submission = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`CreateSuspensionAppealsRequest`].
    /// This method will fail if any of the following fields are not set:
    /// - [`suspension_appeal_submission`](CreateSuspensionAppealsRequestBuilder::suspension_appeal_submission)
    pub fn build(self) -> Result<CreateSuspensionAppealsRequest, BuildError> {
        Ok(CreateSuspensionAppealsRequest {
            account_id: self.account_id,
            suspension_appeal_submission: self
                .suspension_appeal_submission
                .ok_or_else(|| BuildError::missing_field("suspension_appeal_submission"))?,
        })
    }
}
