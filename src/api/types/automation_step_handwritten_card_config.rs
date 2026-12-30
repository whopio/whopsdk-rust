pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
#[serde(transparent)]
pub struct AutomationStepHandwrittenCardConfig {
    /// The design for the front of the card, as `external_message.design_id` on `POST /messages` takes it. Needed to publish.
    pub design_id: Option<String>,
}

impl AutomationStepHandwrittenCardConfig {
    pub fn builder() -> AutomationStepHandwrittenCardConfigBuilder {
        <AutomationStepHandwrittenCardConfigBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct AutomationStepHandwrittenCardConfigBuilder {
    design_id: Option<String>,
}

impl AutomationStepHandwrittenCardConfigBuilder {
    pub fn design_id(mut self, value: impl Into<String>) -> Self {
        self.design_id = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`AutomationStepHandwrittenCardConfig`].
    pub fn build(self) -> Result<AutomationStepHandwrittenCardConfig, BuildError> {
        Ok(AutomationStepHandwrittenCardConfig {
            design_id: self.design_id,
        })
    }
}
