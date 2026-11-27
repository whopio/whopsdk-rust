pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct UpdateRecommendedActionsRequest {
    /// The action's workflow with the arguments to change.
    #[serde(default)]
    pub workflow: UpdateRecommendedActionsRequestWorkflow,
}

impl UpdateRecommendedActionsRequest {
    pub fn builder() -> UpdateRecommendedActionsRequestBuilder {
        <UpdateRecommendedActionsRequestBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct UpdateRecommendedActionsRequestBuilder {
    workflow: Option<UpdateRecommendedActionsRequestWorkflow>,
}

impl UpdateRecommendedActionsRequestBuilder {
    pub fn workflow(mut self, value: UpdateRecommendedActionsRequestWorkflow) -> Self {
        self.workflow = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`UpdateRecommendedActionsRequest`].
    /// This method will fail if any of the following fields are not set:
    /// - [`workflow`](UpdateRecommendedActionsRequestBuilder::workflow)
    pub fn build(self) -> Result<UpdateRecommendedActionsRequest, BuildError> {
        Ok(UpdateRecommendedActionsRequest {
            workflow: self
                .workflow
                .ok_or_else(|| BuildError::missing_field("workflow"))?,
        })
    }
}
