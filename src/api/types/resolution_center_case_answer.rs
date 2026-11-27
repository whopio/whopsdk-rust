pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct ResolutionCenterCaseAnswer {
    #[serde(default)]
    pub attachments: Vec<ResolutionAttachment>,
    /// Unique identifier for the answer, prefixed `inrqi_`.
    #[serde(default)]
    pub id: String,
    /// The question this answers. Which questions a case asks depends on its `reason` and on earlier answers.
    pub question: ResolutionCenterCaseAnswerQuestion,
    /// The customer's answer. Choice questions hold one of their fixed values, and `contacted_on` holds an ISO 8601 date. `null` when an optional question was skipped.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub value: Option<String>,
}

impl ResolutionCenterCaseAnswer {
    pub fn builder() -> ResolutionCenterCaseAnswerBuilder {
        <ResolutionCenterCaseAnswerBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct ResolutionCenterCaseAnswerBuilder {
    attachments: Option<Vec<ResolutionAttachment>>,
    id: Option<String>,
    question: Option<ResolutionCenterCaseAnswerQuestion>,
    value: Option<String>,
}

impl ResolutionCenterCaseAnswerBuilder {
    pub fn attachments(mut self, value: Vec<ResolutionAttachment>) -> Self {
        self.attachments = Some(value);
        self
    }

    pub fn id(mut self, value: impl Into<String>) -> Self {
        self.id = Some(value.into());
        self
    }

    pub fn question(mut self, value: ResolutionCenterCaseAnswerQuestion) -> Self {
        self.question = Some(value);
        self
    }

    pub fn value(mut self, value: impl Into<String>) -> Self {
        self.value = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`ResolutionCenterCaseAnswer`].
    /// This method will fail if any of the following fields are not set:
    /// - [`attachments`](ResolutionCenterCaseAnswerBuilder::attachments)
    /// - [`id`](ResolutionCenterCaseAnswerBuilder::id)
    /// - [`question`](ResolutionCenterCaseAnswerBuilder::question)
    pub fn build(self) -> Result<ResolutionCenterCaseAnswer, BuildError> {
        Ok(ResolutionCenterCaseAnswer {
            attachments: self
                .attachments
                .ok_or_else(|| BuildError::missing_field("attachments"))?,
            id: self.id.ok_or_else(|| BuildError::missing_field("id"))?,
            question: self
                .question
                .ok_or_else(|| BuildError::missing_field("question"))?,
            value: self.value,
        })
    }
}
