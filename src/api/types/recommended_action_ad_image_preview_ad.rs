pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct RecommendedActionAdImagePreviewAd {
    /// Words shown under the image, such as `Meal plans that fit your week`.
    #[serde(default)]
    pub headline: String,
    /// File ID of the ad's image, prefixed `file_`.
    #[serde(default)]
    pub image_id: String,
    /// URL the ad's image loads from.
    #[serde(default)]
    pub image_url: String,
    /// Sentence shown beside the image.
    #[serde(default)]
    pub primary_text: String,
}

impl RecommendedActionAdImagePreviewAd {
    pub fn builder() -> RecommendedActionAdImagePreviewAdBuilder {
        <RecommendedActionAdImagePreviewAdBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct RecommendedActionAdImagePreviewAdBuilder {
    headline: Option<String>,
    image_id: Option<String>,
    image_url: Option<String>,
    primary_text: Option<String>,
}

impl RecommendedActionAdImagePreviewAdBuilder {
    pub fn headline(mut self, value: impl Into<String>) -> Self {
        self.headline = Some(value.into());
        self
    }

    pub fn image_id(mut self, value: impl Into<String>) -> Self {
        self.image_id = Some(value.into());
        self
    }

    pub fn image_url(mut self, value: impl Into<String>) -> Self {
        self.image_url = Some(value.into());
        self
    }

    pub fn primary_text(mut self, value: impl Into<String>) -> Self {
        self.primary_text = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`RecommendedActionAdImagePreviewAd`].
    /// This method will fail if any of the following fields are not set:
    /// - [`headline`](RecommendedActionAdImagePreviewAdBuilder::headline)
    /// - [`image_id`](RecommendedActionAdImagePreviewAdBuilder::image_id)
    /// - [`image_url`](RecommendedActionAdImagePreviewAdBuilder::image_url)
    /// - [`primary_text`](RecommendedActionAdImagePreviewAdBuilder::primary_text)
    pub fn build(self) -> Result<RecommendedActionAdImagePreviewAd, BuildError> {
        Ok(RecommendedActionAdImagePreviewAd {
            headline: self
                .headline
                .ok_or_else(|| BuildError::missing_field("headline"))?,
            image_id: self
                .image_id
                .ok_or_else(|| BuildError::missing_field("image_id"))?,
            image_url: self
                .image_url
                .ok_or_else(|| BuildError::missing_field("image_url"))?,
            primary_text: self
                .primary_text
                .ok_or_else(|| BuildError::missing_field("primary_text"))?,
        })
    }
}
