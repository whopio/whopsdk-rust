pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct CreateFeedbackSubmissionsRequest {
    /// The ID of the account the feedback is about (biz_...), if any. Recorded as context only; it does not require or grant access to that account.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub account_id: Option<String>,
    /// The version of the Whop app the feedback was sent from. Whop's iOS and Android apps set this field. Other sources cannot send it.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub app_version: Option<String>,
    /// The problem or question in plain text, with enough context to act on. Leave out credentials, personal data, and payment details.
    #[serde(default)]
    pub content: String,
    /// The model of the device the Whop app runs on. Whop's iOS and Android apps set this field. Other sources cannot send it.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub device: Option<String>,
    /// The version of the operating system the Whop app runs on. Whop's iOS and Android apps set this field. Other sources cannot send it.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub os_version: Option<String>,
    /// What kind of submission this is. Use api_report_feedback for an issue or api_ask_question for an unanswered question. The other values are reserved for Whop's own clients. These are the hosted MCP server, the Whop CLI, Whop AI chat, and the Whop iOS and Android apps.
    pub source: CreateFeedbackSubmissionsRequestSource,
}

impl CreateFeedbackSubmissionsRequest {
    pub fn builder() -> CreateFeedbackSubmissionsRequestBuilder {
        <CreateFeedbackSubmissionsRequestBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct CreateFeedbackSubmissionsRequestBuilder {
    account_id: Option<String>,
    app_version: Option<String>,
    content: Option<String>,
    device: Option<String>,
    os_version: Option<String>,
    source: Option<CreateFeedbackSubmissionsRequestSource>,
}

impl CreateFeedbackSubmissionsRequestBuilder {
    pub fn account_id(mut self, value: impl Into<String>) -> Self {
        self.account_id = Some(value.into());
        self
    }

    pub fn app_version(mut self, value: impl Into<String>) -> Self {
        self.app_version = Some(value.into());
        self
    }

    pub fn content(mut self, value: impl Into<String>) -> Self {
        self.content = Some(value.into());
        self
    }

    pub fn device(mut self, value: impl Into<String>) -> Self {
        self.device = Some(value.into());
        self
    }

    pub fn os_version(mut self, value: impl Into<String>) -> Self {
        self.os_version = Some(value.into());
        self
    }

    pub fn source(mut self, value: CreateFeedbackSubmissionsRequestSource) -> Self {
        self.source = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`CreateFeedbackSubmissionsRequest`].
    /// This method will fail if any of the following fields are not set:
    /// - [`content`](CreateFeedbackSubmissionsRequestBuilder::content)
    /// - [`source`](CreateFeedbackSubmissionsRequestBuilder::source)
    pub fn build(self) -> Result<CreateFeedbackSubmissionsRequest, BuildError> {
        Ok(CreateFeedbackSubmissionsRequest {
            account_id: self.account_id,
            app_version: self.app_version,
            content: self
                .content
                .ok_or_else(|| BuildError::missing_field("content"))?,
            device: self.device,
            os_version: self.os_version,
            source: self
                .source
                .ok_or_else(|| BuildError::missing_field("source"))?,
        })
    }
}
