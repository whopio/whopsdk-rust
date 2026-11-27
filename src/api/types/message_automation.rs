pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct MessageAutomation {
    /// Automation ID, prefixed `ato_`.
    #[serde(default)]
    pub id: String,
    /// The automation's name.
    #[serde(default)]
    pub name: String,
}

impl MessageAutomation {
    pub fn builder() -> MessageAutomationBuilder {
        <MessageAutomationBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct MessageAutomationBuilder {
    id: Option<String>,
    name: Option<String>,
}

impl MessageAutomationBuilder {
    pub fn id(mut self, value: impl Into<String>) -> Self {
        self.id = Some(value.into());
        self
    }

    pub fn name(mut self, value: impl Into<String>) -> Self {
        self.name = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`MessageAutomation`].
    /// This method will fail if any of the following fields are not set:
    /// - [`id`](MessageAutomationBuilder::id)
    /// - [`name`](MessageAutomationBuilder::name)
    pub fn build(self) -> Result<MessageAutomation, BuildError> {
        Ok(MessageAutomation {
            id: self.id.ok_or_else(|| BuildError::missing_field("id"))?,
            name: self.name.ok_or_else(|| BuildError::missing_field("name"))?,
        })
    }
}
