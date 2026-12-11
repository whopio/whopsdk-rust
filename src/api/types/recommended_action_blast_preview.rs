pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct RecommendedActionBlastPreview {
    /// The audience and recipient count prepared for approval.
    #[serde(default)]
    pub audience: RecommendedActionBlastAudience,
    /// The final email, or null for a chat message.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub email: Option<RecommendedActionEmailPreview>,
}

impl RecommendedActionBlastPreview {
    pub fn builder() -> RecommendedActionBlastPreviewBuilder {
        <RecommendedActionBlastPreviewBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct RecommendedActionBlastPreviewBuilder {
    audience: Option<RecommendedActionBlastAudience>,
    email: Option<RecommendedActionEmailPreview>,
}

impl RecommendedActionBlastPreviewBuilder {
    pub fn audience(mut self, value: RecommendedActionBlastAudience) -> Self {
        self.audience = Some(value);
        self
    }

    pub fn email(mut self, value: RecommendedActionEmailPreview) -> Self {
        self.email = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`RecommendedActionBlastPreview`].
    /// This method will fail if any of the following fields are not set:
    /// - [`audience`](RecommendedActionBlastPreviewBuilder::audience)
    pub fn build(self) -> Result<RecommendedActionBlastPreview, BuildError> {
        Ok(RecommendedActionBlastPreview {
            audience: self
                .audience
                .ok_or_else(|| BuildError::missing_field("audience"))?,
            email: self.email,
        })
    }
}
