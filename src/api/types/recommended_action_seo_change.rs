pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct RecommendedActionSeoChange {
    /// What search engines read on the drafted page.
    #[serde(default)]
    pub after: RecommendedActionSeoPage,
    /// What search engines read on the live page.
    #[serde(default)]
    pub before: RecommendedActionSeoPage,
    /// Path of the page, such as `/pricing`.
    #[serde(default)]
    pub path: String,
}

impl RecommendedActionSeoChange {
    pub fn builder() -> RecommendedActionSeoChangeBuilder {
        <RecommendedActionSeoChangeBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct RecommendedActionSeoChangeBuilder {
    after: Option<RecommendedActionSeoPage>,
    before: Option<RecommendedActionSeoPage>,
    path: Option<String>,
}

impl RecommendedActionSeoChangeBuilder {
    pub fn after(mut self, value: RecommendedActionSeoPage) -> Self {
        self.after = Some(value);
        self
    }

    pub fn before(mut self, value: RecommendedActionSeoPage) -> Self {
        self.before = Some(value);
        self
    }

    pub fn path(mut self, value: impl Into<String>) -> Self {
        self.path = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`RecommendedActionSeoChange`].
    /// This method will fail if any of the following fields are not set:
    /// - [`after`](RecommendedActionSeoChangeBuilder::after)
    /// - [`before`](RecommendedActionSeoChangeBuilder::before)
    /// - [`path`](RecommendedActionSeoChangeBuilder::path)
    pub fn build(self) -> Result<RecommendedActionSeoChange, BuildError> {
        Ok(RecommendedActionSeoChange {
            after: self
                .after
                .ok_or_else(|| BuildError::missing_field("after"))?,
            before: self
                .before
                .ok_or_else(|| BuildError::missing_field("before"))?,
            path: self.path.ok_or_else(|| BuildError::missing_field("path"))?,
        })
    }
}
