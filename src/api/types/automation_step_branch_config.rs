pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct AutomationStepBranchConfig {
    #[serde(default)]
    pub branches: Vec<String>,
    /// The name shown on the step, such as `Has spent over $1,000?`. Up to 255 characters.
    #[serde(default)]
    pub name: String,
}

impl AutomationStepBranchConfig {
    pub fn builder() -> AutomationStepBranchConfigBuilder {
        <AutomationStepBranchConfigBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct AutomationStepBranchConfigBuilder {
    branches: Option<Vec<String>>,
    name: Option<String>,
}

impl AutomationStepBranchConfigBuilder {
    pub fn branches(mut self, value: Vec<String>) -> Self {
        self.branches = Some(value);
        self
    }

    pub fn name(mut self, value: impl Into<String>) -> Self {
        self.name = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`AutomationStepBranchConfig`].
    /// This method will fail if any of the following fields are not set:
    /// - [`branches`](AutomationStepBranchConfigBuilder::branches)
    /// - [`name`](AutomationStepBranchConfigBuilder::name)
    pub fn build(self) -> Result<AutomationStepBranchConfig, BuildError> {
        Ok(AutomationStepBranchConfig {
            branches: self
                .branches
                .ok_or_else(|| BuildError::missing_field("branches"))?,
            name: self.name.ok_or_else(|| BuildError::missing_field("name"))?,
        })
    }
}
