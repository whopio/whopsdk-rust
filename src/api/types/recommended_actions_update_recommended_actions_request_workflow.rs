pub use crate::prelude::*;

/// The action's workflow with the arguments to change.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct UpdateRecommendedActionsRequestWorkflow {
    /// One entry for each step of the action, in the same order.
    #[serde(default)]
    pub steps: Vec<UpdateRecommendedActionsRequestWorkflowStepsItem>,
}

impl UpdateRecommendedActionsRequestWorkflow {
    pub fn builder() -> UpdateRecommendedActionsRequestWorkflowBuilder {
        <UpdateRecommendedActionsRequestWorkflowBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct UpdateRecommendedActionsRequestWorkflowBuilder {
    steps: Option<Vec<UpdateRecommendedActionsRequestWorkflowStepsItem>>,
}

impl UpdateRecommendedActionsRequestWorkflowBuilder {
    pub fn steps(mut self, value: Vec<UpdateRecommendedActionsRequestWorkflowStepsItem>) -> Self {
        self.steps = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`UpdateRecommendedActionsRequestWorkflow`].
    /// This method will fail if any of the following fields are not set:
    /// - [`steps`](UpdateRecommendedActionsRequestWorkflowBuilder::steps)
    pub fn build(self) -> Result<UpdateRecommendedActionsRequestWorkflow, BuildError> {
        Ok(UpdateRecommendedActionsRequestWorkflow {
            steps: self
                .steps
                .ok_or_else(|| BuildError::missing_field("steps"))?,
        })
    }
}
