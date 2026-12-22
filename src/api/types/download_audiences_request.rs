pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct DownloadAudiencesRequest {
    /// The claimed ad campaign ID, prefixed `adcamp_`.
    #[serde(default)]
    pub ad_campaign_id: String,
}

impl DownloadAudiencesRequest {
    pub fn builder() -> DownloadAudiencesRequestBuilder {
        <DownloadAudiencesRequestBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct DownloadAudiencesRequestBuilder {
    ad_campaign_id: Option<String>,
}

impl DownloadAudiencesRequestBuilder {
    pub fn ad_campaign_id(mut self, value: impl Into<String>) -> Self {
        self.ad_campaign_id = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`DownloadAudiencesRequest`].
    /// This method will fail if any of the following fields are not set:
    /// - [`ad_campaign_id`](DownloadAudiencesRequestBuilder::ad_campaign_id)
    pub fn build(self) -> Result<DownloadAudiencesRequest, BuildError> {
        Ok(DownloadAudiencesRequest {
            ad_campaign_id: self
                .ad_campaign_id
                .ok_or_else(|| BuildError::missing_field("ad_campaign_id"))?,
        })
    }
}
