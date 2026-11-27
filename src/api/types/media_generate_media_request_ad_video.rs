pub use crate::prelude::*;

/// Makes a video ad: Whop writes the prompt, picks product photos, and adds a voiceover with captions. The video is 15 seconds at `720p` in 9:16. Video only. Can't be combined with `prompt`, `reference_media`, `duration_seconds` or `resolution`.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct GenerateMediaRequestAdVideo {
    /// An ad of the account, prefixed `ad_`. The video sells that ad's landing page and avoids what content review turned down in it. Omit it to sell the account's own products.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ad_id: Option<String>,
}

impl GenerateMediaRequestAdVideo {
    pub fn builder() -> GenerateMediaRequestAdVideoBuilder {
        <GenerateMediaRequestAdVideoBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct GenerateMediaRequestAdVideoBuilder {
    ad_id: Option<String>,
}

impl GenerateMediaRequestAdVideoBuilder {
    pub fn ad_id(mut self, value: impl Into<String>) -> Self {
        self.ad_id = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`GenerateMediaRequestAdVideo`].
    pub fn build(self) -> Result<GenerateMediaRequestAdVideo, BuildError> {
        Ok(GenerateMediaRequestAdVideo { ad_id: self.ad_id })
    }
}
