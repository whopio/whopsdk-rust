pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct PreviewAutomationStepsRequest {
    /// The account to preview for, prefixed `biz_`. Required without `member_id`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub account_id: Option<String>,
    /// The member to preview the step for, prefixed `mber_`. Without one, the step previews with its code's `example`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub member_id: Option<String>,
    /// ID of the record the automation's trigger event was about for this member, such as a `pay_` payment. Needs `member_id`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub trigger_resource_id: Option<String>,
}

impl PreviewAutomationStepsRequest {
    pub fn builder() -> PreviewAutomationStepsRequestBuilder {
        <PreviewAutomationStepsRequestBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct PreviewAutomationStepsRequestBuilder {
    account_id: Option<String>,
    member_id: Option<String>,
    trigger_resource_id: Option<String>,
}

impl PreviewAutomationStepsRequestBuilder {
    pub fn account_id(mut self, value: impl Into<String>) -> Self {
        self.account_id = Some(value.into());
        self
    }

    pub fn member_id(mut self, value: impl Into<String>) -> Self {
        self.member_id = Some(value.into());
        self
    }

    pub fn trigger_resource_id(mut self, value: impl Into<String>) -> Self {
        self.trigger_resource_id = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`PreviewAutomationStepsRequest`].
    pub fn build(self) -> Result<PreviewAutomationStepsRequest, BuildError> {
        Ok(PreviewAutomationStepsRequest {
            account_id: self.account_id,
            member_id: self.member_id,
            trigger_resource_id: self.trigger_resource_id,
        })
    }
}
