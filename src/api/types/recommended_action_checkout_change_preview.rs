pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct RecommendedActionCheckoutChangePreview {
    /// The checkout as it stands.
    #[serde(default)]
    pub control: RecommendedActionCheckoutPreviewSide,
    /// Plan the two checkouts are previewed on, prefixed `plan_`.
    #[serde(default)]
    pub plan_id: String,
    /// The checkout with the change.
    #[serde(default)]
    pub treatment: RecommendedActionCheckoutPreviewSide,
}

impl RecommendedActionCheckoutChangePreview {
    pub fn builder() -> RecommendedActionCheckoutChangePreviewBuilder {
        <RecommendedActionCheckoutChangePreviewBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct RecommendedActionCheckoutChangePreviewBuilder {
    control: Option<RecommendedActionCheckoutPreviewSide>,
    plan_id: Option<String>,
    treatment: Option<RecommendedActionCheckoutPreviewSide>,
}

impl RecommendedActionCheckoutChangePreviewBuilder {
    pub fn control(mut self, value: RecommendedActionCheckoutPreviewSide) -> Self {
        self.control = Some(value);
        self
    }

    pub fn plan_id(mut self, value: impl Into<String>) -> Self {
        self.plan_id = Some(value.into());
        self
    }

    pub fn treatment(mut self, value: RecommendedActionCheckoutPreviewSide) -> Self {
        self.treatment = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`RecommendedActionCheckoutChangePreview`].
    /// This method will fail if any of the following fields are not set:
    /// - [`control`](RecommendedActionCheckoutChangePreviewBuilder::control)
    /// - [`plan_id`](RecommendedActionCheckoutChangePreviewBuilder::plan_id)
    /// - [`treatment`](RecommendedActionCheckoutChangePreviewBuilder::treatment)
    pub fn build(self) -> Result<RecommendedActionCheckoutChangePreview, BuildError> {
        Ok(RecommendedActionCheckoutChangePreview {
            control: self
                .control
                .ok_or_else(|| BuildError::missing_field("control"))?,
            plan_id: self
                .plan_id
                .ok_or_else(|| BuildError::missing_field("plan_id"))?,
            treatment: self
                .treatment
                .ok_or_else(|| BuildError::missing_field("treatment"))?,
        })
    }
}
