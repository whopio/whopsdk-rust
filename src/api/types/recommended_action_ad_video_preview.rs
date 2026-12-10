pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct RecommendedActionAdVideoPreview {
    /// Button on the ad.
    pub call_to_action: RecommendedActionAdVideoPreviewCallToAction,
    /// Words shown under the video, such as `Meal plans that fit your week`.
    #[serde(default)]
    pub headline: String,
    /// Sentence shown beside the video.
    #[serde(default)]
    pub primary_text: String,
    /// Page the ad links to.
    #[serde(default)]
    pub url: String,
    /// File ID of the ad's video, prefixed `file_`. Running the action launches a new ad campaign with this video ad.
    #[serde(default)]
    pub video_id: String,
    /// URL the ad's video plays from.
    #[serde(default)]
    pub video_url: String,
}

impl RecommendedActionAdVideoPreview {
    pub fn builder() -> RecommendedActionAdVideoPreviewBuilder {
        <RecommendedActionAdVideoPreviewBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct RecommendedActionAdVideoPreviewBuilder {
    call_to_action: Option<RecommendedActionAdVideoPreviewCallToAction>,
    headline: Option<String>,
    primary_text: Option<String>,
    url: Option<String>,
    video_id: Option<String>,
    video_url: Option<String>,
}

impl RecommendedActionAdVideoPreviewBuilder {
    pub fn call_to_action(mut self, value: RecommendedActionAdVideoPreviewCallToAction) -> Self {
        self.call_to_action = Some(value);
        self
    }

    pub fn headline(mut self, value: impl Into<String>) -> Self {
        self.headline = Some(value.into());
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

    pub fn video_id(mut self, value: impl Into<String>) -> Self {
        self.video_id = Some(value.into());
        self
    }

    pub fn video_url(mut self, value: impl Into<String>) -> Self {
        self.video_url = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`RecommendedActionAdVideoPreview`].
    /// This method will fail if any of the following fields are not set:
    /// - [`call_to_action`](RecommendedActionAdVideoPreviewBuilder::call_to_action)
    /// - [`headline`](RecommendedActionAdVideoPreviewBuilder::headline)
    /// - [`primary_text`](RecommendedActionAdVideoPreviewBuilder::primary_text)
    /// - [`url`](RecommendedActionAdVideoPreviewBuilder::url)
    /// - [`video_id`](RecommendedActionAdVideoPreviewBuilder::video_id)
    /// - [`video_url`](RecommendedActionAdVideoPreviewBuilder::video_url)
    pub fn build(self) -> Result<RecommendedActionAdVideoPreview, BuildError> {
        Ok(RecommendedActionAdVideoPreview {
            call_to_action: self
                .call_to_action
                .ok_or_else(|| BuildError::missing_field("call_to_action"))?,
            headline: self
                .headline
                .ok_or_else(|| BuildError::missing_field("headline"))?,
            primary_text: self
                .primary_text
                .ok_or_else(|| BuildError::missing_field("primary_text"))?,
            url: self.url.ok_or_else(|| BuildError::missing_field("url"))?,
            video_id: self
                .video_id
                .ok_or_else(|| BuildError::missing_field("video_id"))?,
            video_url: self
                .video_url
                .ok_or_else(|| BuildError::missing_field("video_url"))?,
        })
    }
}
