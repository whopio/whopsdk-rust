pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct CreateSuspensionAppealsRequestSuspensionAppealSubmissionAccountsItem {
    #[serde(default)]
    pub id: String,
    #[serde(default)]
    pub suspended_at: String,
}

impl CreateSuspensionAppealsRequestSuspensionAppealSubmissionAccountsItem {
    pub fn builder() -> CreateSuspensionAppealsRequestSuspensionAppealSubmissionAccountsItemBuilder
    {
        <CreateSuspensionAppealsRequestSuspensionAppealSubmissionAccountsItemBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct CreateSuspensionAppealsRequestSuspensionAppealSubmissionAccountsItemBuilder {
    id: Option<String>,
    suspended_at: Option<String>,
}

impl CreateSuspensionAppealsRequestSuspensionAppealSubmissionAccountsItemBuilder {
    pub fn id(mut self, value: impl Into<String>) -> Self {
        self.id = Some(value.into());
        self
    }

    pub fn suspended_at(mut self, value: impl Into<String>) -> Self {
        self.suspended_at = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`CreateSuspensionAppealsRequestSuspensionAppealSubmissionAccountsItem`].
    /// This method will fail if any of the following fields are not set:
    /// - [`id`](CreateSuspensionAppealsRequestSuspensionAppealSubmissionAccountsItemBuilder::id)
    /// - [`suspended_at`](CreateSuspensionAppealsRequestSuspensionAppealSubmissionAccountsItemBuilder::suspended_at)
    pub fn build(
        self,
    ) -> Result<CreateSuspensionAppealsRequestSuspensionAppealSubmissionAccountsItem, BuildError>
    {
        Ok(
            CreateSuspensionAppealsRequestSuspensionAppealSubmissionAccountsItem {
                id: self.id.ok_or_else(|| BuildError::missing_field("id"))?,
                suspended_at: self
                    .suspended_at
                    .ok_or_else(|| BuildError::missing_field("suspended_at"))?,
            },
        )
    }
}
