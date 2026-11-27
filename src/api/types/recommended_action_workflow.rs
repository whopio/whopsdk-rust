pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct RecommendedActionWorkflow {
    /// The `Api-Version-Date` every step is sent with, such as `2026-11-14`. The arguments of each step have the shape of this version.
    #[serde(default)]
    pub api_version: String,
    #[serde(default)]
    pub steps: Vec<RecommendedActionWorkflowStep>,
}

impl RecommendedActionWorkflow {
    pub fn builder() -> RecommendedActionWorkflowBuilder {
        <RecommendedActionWorkflowBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct RecommendedActionWorkflowBuilder {
    api_version: Option<String>,
    steps: Option<Vec<RecommendedActionWorkflowStep>>,
}

impl RecommendedActionWorkflowBuilder {
    pub fn api_version(mut self, value: impl Into<String>) -> Self {
        self.api_version = Some(value.into());
        self
    }

    pub fn steps(mut self, value: Vec<RecommendedActionWorkflowStep>) -> Self {
        self.steps = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`RecommendedActionWorkflow`].
    /// This method will fail if any of the following fields are not set:
    /// - [`api_version`](RecommendedActionWorkflowBuilder::api_version)
    /// - [`steps`](RecommendedActionWorkflowBuilder::steps)
    pub fn build(self) -> Result<RecommendedActionWorkflow, BuildError> {
        Ok(RecommendedActionWorkflow {
            api_version: self
                .api_version
                .ok_or_else(|| BuildError::missing_field("api_version"))?,
            steps: self
                .steps
                .ok_or_else(|| BuildError::missing_field("steps"))?,
        })
    }
}
