pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct RecommendedActionWorkflowStep {
    /// The input of the operation under `api_version`. It holds the path, query and body parameters in one map. A value of the form `{{steps[<index>].<field>}}` reads a field from the response of an earlier step. `<index>` is that step's position in `steps`, counting from 0. The value is replaced before the step is sent.
    #[serde(default)]
    pub arguments: HashMap<String, serde_json::Value>,
    /// Why the call did not go through. `null` when the step succeeded or was not sent.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub error: Option<String>,
    /// The `operationId` of the API operation the step calls, such as `createExperiment`.
    #[serde(default)]
    pub operation: String,
    /// Where the step is in the run. `pending` until the run sends it. `skipped` means an earlier step failed, so this step was not sent.
    pub status: RecommendedActionWorkflowStepStatus,
    /// One sentence for the account owner about what the step changes, such as `Add a one-time wash button in the hero`.
    #[serde(default)]
    pub title: String,
}

impl RecommendedActionWorkflowStep {
    pub fn builder() -> RecommendedActionWorkflowStepBuilder {
        <RecommendedActionWorkflowStepBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct RecommendedActionWorkflowStepBuilder {
    arguments: Option<HashMap<String, serde_json::Value>>,
    error: Option<String>,
    operation: Option<String>,
    status: Option<RecommendedActionWorkflowStepStatus>,
    title: Option<String>,
}

impl RecommendedActionWorkflowStepBuilder {
    pub fn arguments(mut self, value: HashMap<String, serde_json::Value>) -> Self {
        self.arguments = Some(value);
        self
    }

    pub fn error(mut self, value: impl Into<String>) -> Self {
        self.error = Some(value.into());
        self
    }

    pub fn operation(mut self, value: impl Into<String>) -> Self {
        self.operation = Some(value.into());
        self
    }

    pub fn status(mut self, value: RecommendedActionWorkflowStepStatus) -> Self {
        self.status = Some(value);
        self
    }

    pub fn title(mut self, value: impl Into<String>) -> Self {
        self.title = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`RecommendedActionWorkflowStep`].
    /// This method will fail if any of the following fields are not set:
    /// - [`arguments`](RecommendedActionWorkflowStepBuilder::arguments)
    /// - [`operation`](RecommendedActionWorkflowStepBuilder::operation)
    /// - [`status`](RecommendedActionWorkflowStepBuilder::status)
    /// - [`title`](RecommendedActionWorkflowStepBuilder::title)
    pub fn build(self) -> Result<RecommendedActionWorkflowStep, BuildError> {
        Ok(RecommendedActionWorkflowStep {
            arguments: self
                .arguments
                .ok_or_else(|| BuildError::missing_field("arguments"))?,
            error: self.error,
            operation: self
                .operation
                .ok_or_else(|| BuildError::missing_field("operation"))?,
            status: self
                .status
                .ok_or_else(|| BuildError::missing_field("status"))?,
            title: self
                .title
                .ok_or_else(|| BuildError::missing_field("title"))?,
        })
    }
}
