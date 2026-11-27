pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct GenerateMediaRequest {
    /// Account ID, prefixed `biz_`. Defaults to the account the API key belongs to.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub account_id: Option<String>,
    /// Makes a video ad: Whop writes the prompt, picks product photos, and adds a voiceover with captions. The video is 15 seconds at `720p` in 9:16. Video only. Can't be combined with `prompt`, `reference_media`, `duration_seconds` or `resolution`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ad_video: Option<GenerateMediaRequestAdVideo>,
    /// Video length in seconds. Video only; defaults to 5.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub duration_seconds: Option<i64>,
    /// What to generate. Up to 2,000 characters. Required unless `ad_video` is set.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub prompt: Option<String>,
    /// Optional reference file IDs (`file_` prefixed), up to 4. Images guide the output: for video, a single image seeds the opening frame; multiple images guide subject and style instead. Include one video to remake it: its motion and scene are kept and the images are swapped in. Video only; needs an image and can't be combined with `duration_seconds`. The output matches the video's length, up to 30 seconds, and is billed on it.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reference_media: Option<Vec<String>>,
    /// Video resolution. Video only; defaults to `1080p`. `1080p` is not supported by Seedance 2.0 Fast or Mini; `4k` is only supported by Seedance 2.0.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub resolution: Option<GenerateMediaRequestResolution>,
    /// The kind of media to generate.
    pub r#type: GenerateMediaRequestType,
}

impl GenerateMediaRequest {
    pub fn builder() -> GenerateMediaRequestBuilder {
        <GenerateMediaRequestBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct GenerateMediaRequestBuilder {
    account_id: Option<String>,
    ad_video: Option<GenerateMediaRequestAdVideo>,
    duration_seconds: Option<i64>,
    prompt: Option<String>,
    reference_media: Option<Vec<String>>,
    resolution: Option<GenerateMediaRequestResolution>,
    r#type: Option<GenerateMediaRequestType>,
}

impl GenerateMediaRequestBuilder {
    pub fn account_id(mut self, value: impl Into<String>) -> Self {
        self.account_id = Some(value.into());
        self
    }

    pub fn ad_video(mut self, value: GenerateMediaRequestAdVideo) -> Self {
        self.ad_video = Some(value);
        self
    }

    pub fn duration_seconds(mut self, value: i64) -> Self {
        self.duration_seconds = Some(value);
        self
    }

    pub fn prompt(mut self, value: impl Into<String>) -> Self {
        self.prompt = Some(value.into());
        self
    }

    pub fn reference_media(mut self, value: Vec<String>) -> Self {
        self.reference_media = Some(value);
        self
    }

    pub fn resolution(mut self, value: GenerateMediaRequestResolution) -> Self {
        self.resolution = Some(value);
        self
    }

    pub fn r#type(mut self, value: GenerateMediaRequestType) -> Self {
        self.r#type = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`GenerateMediaRequest`].
    /// This method will fail if any of the following fields are not set:
    /// - [`r#type`](GenerateMediaRequestBuilder::r#type)
    pub fn build(self) -> Result<GenerateMediaRequest, BuildError> {
        Ok(GenerateMediaRequest {
            account_id: self.account_id,
            ad_video: self.ad_video,
            duration_seconds: self.duration_seconds,
            prompt: self.prompt,
            reference_media: self.reference_media,
            resolution: self.resolution,
            r#type: self
                .r#type
                .ok_or_else(|| BuildError::missing_field("r#type"))?,
        })
    }
}
