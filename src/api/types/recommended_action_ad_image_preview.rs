pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct RecommendedActionAdImagePreview {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ads: Option<Vec<RecommendedActionAdImagePreviewAd>>,
    /// Button on the ad.
    pub call_to_action: RecommendedActionAdImagePreviewCallToAction,
    /// Words shown under the image, such as `Meal plans that fit your week`.
    #[serde(default)]
    pub headline: String,
    /// File ID of the ad's image, prefixed `file_`. Running the action creates an ad with this image.
    #[serde(default)]
    pub image_id: String,
    /// URL the ad's image loads from.
    #[serde(default)]
    pub image_url: String,
    /// Sentence shown beside the image.
    #[serde(default)]
    pub primary_text: String,
    /// Page the ad links to.
    #[serde(default)]
    pub url: String,
}

impl RecommendedActionAdImagePreview {
    pub fn builder() -> RecommendedActionAdImagePreviewBuilder {
        <RecommendedActionAdImagePreviewBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct RecommendedActionAdImagePreviewBuilder {
    ads: Option<Vec<RecommendedActionAdImagePreviewAd>>,
    call_to_action: Option<RecommendedActionAdImagePreviewCallToAction>,
    headline: Option<String>,
    image_id: Option<String>,
    image_url: Option<String>,
    primary_text: Option<String>,
    url: Option<String>,
}

impl RecommendedActionAdImagePreviewBuilder {
    pub fn ads(mut self, value: Vec<RecommendedActionAdImagePreviewAd>) -> Self {
        self.ads = Some(value);
        self
    }

    pub fn call_to_action(mut self, value: RecommendedActionAdImagePreviewCallToAction) -> Self {
        self.call_to_action = Some(value);
        self
    }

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

    pub fn url(mut self, value: impl Into<String>) -> Self {
        self.url = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`RecommendedActionAdImagePreview`].
    /// This method will fail if any of the following fields are not set:
    /// - [`call_to_action`](RecommendedActionAdImagePreviewBuilder::call_to_action)
    /// - [`headline`](RecommendedActionAdImagePreviewBuilder::headline)
    /// - [`image_id`](RecommendedActionAdImagePreviewBuilder::image_id)
    /// - [`image_url`](RecommendedActionAdImagePreviewBuilder::image_url)
    /// - [`primary_text`](RecommendedActionAdImagePreviewBuilder::primary_text)
    /// - [`url`](RecommendedActionAdImagePreviewBuilder::url)
    pub fn build(self) -> Result<RecommendedActionAdImagePreview, BuildError> {
        Ok(RecommendedActionAdImagePreview {
            ads: self.ads,
            call_to_action: self
                .call_to_action
                .ok_or_else(|| BuildError::missing_field("call_to_action"))?,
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
            url: self.url.ok_or_else(|| BuildError::missing_field("url"))?,
        })
    }
}
