pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct CreateResolutionCenterCasesRequestAnswersItem {
    /// Up to 5 files for this answer, by existing file `id` or `direct_upload_id`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub attachments: Option<Vec<CreateResolutionCenterCasesRequestAnswersItemAttachmentsItem>>,
    /// The question this answers.
    pub question: CreateResolutionCenterCasesRequestAnswersItemQuestion,
    /// The answer, up to 500 characters. A choice question takes one of its fixed values, and `contacted_on` takes an ISO 8601 date. `purchased`, `missing_items`, `promised`, `received_instead`, `quality_issue` and `merchant_reply` need at least 20 characters.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub value: Option<String>,
}

impl CreateResolutionCenterCasesRequestAnswersItem {
    pub fn builder() -> CreateResolutionCenterCasesRequestAnswersItemBuilder {
        <CreateResolutionCenterCasesRequestAnswersItemBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct CreateResolutionCenterCasesRequestAnswersItemBuilder {
    attachments: Option<Vec<CreateResolutionCenterCasesRequestAnswersItemAttachmentsItem>>,
    question: Option<CreateResolutionCenterCasesRequestAnswersItemQuestion>,
    value: Option<String>,
}

impl CreateResolutionCenterCasesRequestAnswersItemBuilder {
    pub fn attachments(
        mut self,
        value: Vec<CreateResolutionCenterCasesRequestAnswersItemAttachmentsItem>,
    ) -> Self {
        self.attachments = Some(value);
        self
    }

    pub fn question(
        mut self,
        value: CreateResolutionCenterCasesRequestAnswersItemQuestion,
    ) -> Self {
        self.question = Some(value);
        self
    }

    pub fn value(mut self, value: impl Into<String>) -> Self {
        self.value = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`CreateResolutionCenterCasesRequestAnswersItem`].
    /// This method will fail if any of the following fields are not set:
    /// - [`question`](CreateResolutionCenterCasesRequestAnswersItemBuilder::question)
    pub fn build(self) -> Result<CreateResolutionCenterCasesRequestAnswersItem, BuildError> {
        Ok(CreateResolutionCenterCasesRequestAnswersItem {
            attachments: self.attachments,
            question: self
                .question
                .ok_or_else(|| BuildError::missing_field("question"))?,
            value: self.value,
        })
    }
}
