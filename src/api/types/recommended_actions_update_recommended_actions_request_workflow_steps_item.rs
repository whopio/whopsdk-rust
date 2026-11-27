pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct UpdateRecommendedActionsRequestWorkflowStepsItem {
    /// The input of the operation under `api_version`. It holds the path, query and body parameters in one map. A value of the form `{{steps[<index>].<field>}}` reads a field from the response of an earlier step. `<index>` is that step's position in `steps`, counting from 0. The value is replaced before the step is sent.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub arguments: Option<HashMap<String, serde_json::Value>>,
    /// The step's error. It can't be changed.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub error: Option<String>,
    /// The step's operation. It can't be changed.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub operation: Option<String>,
    /// The step's status. It can't be changed.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub status: Option<UpdateRecommendedActionsRequestWorkflowStepsItemStatus>,
    /// The step's title. It can't be changed.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub title: Option<String>,
}

impl UpdateRecommendedActionsRequestWorkflowStepsItem {
    pub fn builder() -> UpdateRecommendedActionsRequestWorkflowStepsItemBuilder {
        <UpdateRecommendedActionsRequestWorkflowStepsItemBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct UpdateRecommendedActionsRequestWorkflowStepsItemBuilder {
    arguments: Option<HashMap<String, serde_json::Value>>,
    error: Option<String>,
    operation: Option<String>,
    status: Option<UpdateRecommendedActionsRequestWorkflowStepsItemStatus>,
    title: Option<String>,
}

impl UpdateRecommendedActionsRequestWorkflowStepsItemBuilder {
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

    pub fn status(mut self, value: UpdateRecommendedActionsRequestWorkflowStepsItemStatus) -> Self {
        self.status = Some(value);
        self
    }

    pub fn title(mut self, value: impl Into<String>) -> Self {
        self.title = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`UpdateRecommendedActionsRequestWorkflowStepsItem`].
    pub fn build(self) -> Result<UpdateRecommendedActionsRequestWorkflowStepsItem, BuildError> {
        Ok(UpdateRecommendedActionsRequestWorkflowStepsItem {
            arguments: self.arguments,
            error: self.error,
            operation: self.operation,
            status: self.status,
            title: self.title,
        })
    }
}
