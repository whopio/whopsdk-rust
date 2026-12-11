pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct RecommendedActionAutomationPreview {
    /// The automation the action writes a new version of, prefixed `ato_`. The action's `workflow` steps are the changes to its draft.
    #[serde(default)]
    pub automation_id: String,
    /// The event that enrolls a member in the automation. `null` when members are enrolled by hand.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub trigger_event: Option<RecommendedActionAutomationPreviewTriggerEvent>,
}

impl RecommendedActionAutomationPreview {
    pub fn builder() -> RecommendedActionAutomationPreviewBuilder {
        <RecommendedActionAutomationPreviewBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct RecommendedActionAutomationPreviewBuilder {
    automation_id: Option<String>,
    trigger_event: Option<RecommendedActionAutomationPreviewTriggerEvent>,
}

impl RecommendedActionAutomationPreviewBuilder {
    pub fn automation_id(mut self, value: impl Into<String>) -> Self {
        self.automation_id = Some(value.into());
        self
    }

    pub fn trigger_event(mut self, value: RecommendedActionAutomationPreviewTriggerEvent) -> Self {
        self.trigger_event = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`RecommendedActionAutomationPreview`].
    /// This method will fail if any of the following fields are not set:
    /// - [`automation_id`](RecommendedActionAutomationPreviewBuilder::automation_id)
    pub fn build(self) -> Result<RecommendedActionAutomationPreview, BuildError> {
        Ok(RecommendedActionAutomationPreview {
            automation_id: self
                .automation_id
                .ok_or_else(|| BuildError::missing_field("automation_id"))?,
            trigger_event: self.trigger_event,
        })
    }
}
