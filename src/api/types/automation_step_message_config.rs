pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct AutomationStepMessageConfig {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub attachment_ids: Option<Vec<String>>,
    /// The team member the message comes from, as a user ID prefixed `user_`. Only that member can name themselves. `null` sends as the account owner.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sender_id: Option<String>,
}

impl AutomationStepMessageConfig {
    pub fn builder() -> AutomationStepMessageConfigBuilder {
        <AutomationStepMessageConfigBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct AutomationStepMessageConfigBuilder {
    attachment_ids: Option<Vec<String>>,
    sender_id: Option<String>,
}

impl AutomationStepMessageConfigBuilder {
    pub fn attachment_ids(mut self, value: Vec<String>) -> Self {
        self.attachment_ids = Some(value);
        self
    }

    pub fn sender_id(mut self, value: impl Into<String>) -> Self {
        self.sender_id = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`AutomationStepMessageConfig`].
    pub fn build(self) -> Result<AutomationStepMessageConfig, BuildError> {
        Ok(AutomationStepMessageConfig {
            attachment_ids: self.attachment_ids,
            sender_id: self.sender_id,
        })
    }
}
