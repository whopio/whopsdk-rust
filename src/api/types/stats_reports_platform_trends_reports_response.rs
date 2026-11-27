pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct PlatformTrendsReportsResponse {
    #[serde(default)]
    pub data: PlatformTrendsReportsResponseData,
    #[serde(default)]
    pub page_info: PlatformTrendsReportsResponsePageInfo,
}

impl PlatformTrendsReportsResponse {
    pub fn builder() -> PlatformTrendsReportsResponseBuilder {
        <PlatformTrendsReportsResponseBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct PlatformTrendsReportsResponseBuilder {
    data: Option<PlatformTrendsReportsResponseData>,
    page_info: Option<PlatformTrendsReportsResponsePageInfo>,
}

impl PlatformTrendsReportsResponseBuilder {
    pub fn data(mut self, value: PlatformTrendsReportsResponseData) -> Self {
        self.data = Some(value);
        self
    }

    pub fn page_info(mut self, value: PlatformTrendsReportsResponsePageInfo) -> Self {
        self.page_info = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`PlatformTrendsReportsResponse`].
    /// This method will fail if any of the following fields are not set:
    /// - [`data`](PlatformTrendsReportsResponseBuilder::data)
    /// - [`page_info`](PlatformTrendsReportsResponseBuilder::page_info)
    pub fn build(self) -> Result<PlatformTrendsReportsResponse, BuildError> {
        Ok(PlatformTrendsReportsResponse {
            data: self.data.ok_or_else(|| BuildError::missing_field("data"))?,
            page_info: self
                .page_info
                .ok_or_else(|| BuildError::missing_field("page_info"))?,
        })
    }
}
