pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct MediaAssetsAdVideo {
    /// The ad, prefixed `ad_`, whose landing page the video sells. `null` when the video sells the account's own products.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ad_id: Option<String>,
}

impl MediaAssetsAdVideo {
    pub fn builder() -> MediaAssetsAdVideoBuilder {
        <MediaAssetsAdVideoBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct MediaAssetsAdVideoBuilder {
    ad_id: Option<String>,
}

impl MediaAssetsAdVideoBuilder {
    pub fn ad_id(mut self, value: impl Into<String>) -> Self {
        self.ad_id = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`MediaAssetsAdVideo`].
    pub fn build(self) -> Result<MediaAssetsAdVideo, BuildError> {
        Ok(MediaAssetsAdVideo { ad_id: self.ad_id })
    }
}
