pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct AutomationStepEmailConfig {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub attachment_ids: Option<Vec<String>>,
    /// The mailbox the email comes from, prefixed `emaddr_`: an email address on the account whose domain can send email. Naming one needs what `/email_addresses` asks to use it. `null` sends from the account's name through Whop.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sender_id: Option<String>,
}

impl AutomationStepEmailConfig {
    pub fn builder() -> AutomationStepEmailConfigBuilder {
        <AutomationStepEmailConfigBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct AutomationStepEmailConfigBuilder {
    attachment_ids: Option<Vec<String>>,
    sender_id: Option<String>,
}

impl AutomationStepEmailConfigBuilder {
    pub fn attachment_ids(mut self, value: Vec<String>) -> Self {
        self.attachment_ids = Some(value);
        self
    }

    pub fn sender_id(mut self, value: impl Into<String>) -> Self {
        self.sender_id = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`AutomationStepEmailConfig`].
    pub fn build(self) -> Result<AutomationStepEmailConfig, BuildError> {
        Ok(AutomationStepEmailConfig {
            attachment_ids: self.attachment_ids,
            sender_id: self.sender_id,
        })
    }
}
