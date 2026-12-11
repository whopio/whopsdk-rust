pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct RecommendedActionBlastAudience {
    /// Recipients counted when the recommendation was written.
    #[serde(default)]
    pub count: i64,
    /// The selected audience's display name.
    #[serde(default)]
    pub label: String,
}

impl RecommendedActionBlastAudience {
    pub fn builder() -> RecommendedActionBlastAudienceBuilder {
        <RecommendedActionBlastAudienceBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct RecommendedActionBlastAudienceBuilder {
    count: Option<i64>,
    label: Option<String>,
}

impl RecommendedActionBlastAudienceBuilder {
    pub fn count(mut self, value: i64) -> Self {
        self.count = Some(value);
        self
    }

    pub fn label(mut self, value: impl Into<String>) -> Self {
        self.label = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`RecommendedActionBlastAudience`].
    /// This method will fail if any of the following fields are not set:
    /// - [`count`](RecommendedActionBlastAudienceBuilder::count)
    /// - [`label`](RecommendedActionBlastAudienceBuilder::label)
    pub fn build(self) -> Result<RecommendedActionBlastAudience, BuildError> {
        Ok(RecommendedActionBlastAudience {
            count: self
                .count
                .ok_or_else(|| BuildError::missing_field("count"))?,
            label: self
                .label
                .ok_or_else(|| BuildError::missing_field("label"))?,
        })
    }
}
