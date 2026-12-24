pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct RecommendedActionSeoPage {
    /// Description of the page in search results. `null` when the page has none.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    /// Main heading of the page. `null` when the page has none.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub heading: Option<String>,
    /// Number of images on the page with no alt text.
    #[serde(default)]
    pub images_missing_alt: i64,
    /// Title of the page in search results. `null` when the page has none.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub title: Option<String>,
}

impl RecommendedActionSeoPage {
    pub fn builder() -> RecommendedActionSeoPageBuilder {
        <RecommendedActionSeoPageBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct RecommendedActionSeoPageBuilder {
    description: Option<String>,
    heading: Option<String>,
    images_missing_alt: Option<i64>,
    title: Option<String>,
}

impl RecommendedActionSeoPageBuilder {
    pub fn description(mut self, value: impl Into<String>) -> Self {
        self.description = Some(value.into());
        self
    }

    pub fn heading(mut self, value: impl Into<String>) -> Self {
        self.heading = Some(value.into());
        self
    }

    pub fn images_missing_alt(mut self, value: i64) -> Self {
        self.images_missing_alt = Some(value);
        self
    }

    pub fn title(mut self, value: impl Into<String>) -> Self {
        self.title = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`RecommendedActionSeoPage`].
    /// This method will fail if any of the following fields are not set:
    /// - [`images_missing_alt`](RecommendedActionSeoPageBuilder::images_missing_alt)
    pub fn build(self) -> Result<RecommendedActionSeoPage, BuildError> {
        Ok(RecommendedActionSeoPage {
            description: self.description,
            heading: self.heading,
            images_missing_alt: self
                .images_missing_alt
                .ok_or_else(|| BuildError::missing_field("images_missing_alt"))?,
            title: self.title,
        })
    }
}
