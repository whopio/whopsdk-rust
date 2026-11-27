pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct CreateSuspensionAppealsRequestSuspensionAppealSubmissionProofsItem {
    /// How that purchase was fulfilled. Must contain at least 25 words.
    #[serde(default)]
    pub explanation: String,
    /// Private file IDs supporting this proof.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub file_ids: Option<Vec<String>>,
    /// A receipt ID from the context.
    #[serde(default)]
    pub receipt_id: String,
}

impl CreateSuspensionAppealsRequestSuspensionAppealSubmissionProofsItem {
    pub fn builder() -> CreateSuspensionAppealsRequestSuspensionAppealSubmissionProofsItemBuilder {
        <CreateSuspensionAppealsRequestSuspensionAppealSubmissionProofsItemBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct CreateSuspensionAppealsRequestSuspensionAppealSubmissionProofsItemBuilder {
    explanation: Option<String>,
    file_ids: Option<Vec<String>>,
    receipt_id: Option<String>,
}

impl CreateSuspensionAppealsRequestSuspensionAppealSubmissionProofsItemBuilder {
    pub fn explanation(mut self, value: impl Into<String>) -> Self {
        self.explanation = Some(value.into());
        self
    }

    pub fn file_ids(mut self, value: Vec<String>) -> Self {
        self.file_ids = Some(value);
        self
    }

    pub fn receipt_id(mut self, value: impl Into<String>) -> Self {
        self.receipt_id = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`CreateSuspensionAppealsRequestSuspensionAppealSubmissionProofsItem`].
    /// This method will fail if any of the following fields are not set:
    /// - [`explanation`](CreateSuspensionAppealsRequestSuspensionAppealSubmissionProofsItemBuilder::explanation)
    /// - [`receipt_id`](CreateSuspensionAppealsRequestSuspensionAppealSubmissionProofsItemBuilder::receipt_id)
    pub fn build(
        self,
    ) -> Result<CreateSuspensionAppealsRequestSuspensionAppealSubmissionProofsItem, BuildError>
    {
        Ok(
            CreateSuspensionAppealsRequestSuspensionAppealSubmissionProofsItem {
                explanation: self
                    .explanation
                    .ok_or_else(|| BuildError::missing_field("explanation"))?,
                file_ids: self.file_ids,
                receipt_id: self
                    .receipt_id
                    .ok_or_else(|| BuildError::missing_field("receipt_id"))?,
            },
        )
    }
}
