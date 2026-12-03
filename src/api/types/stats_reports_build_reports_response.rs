pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct BuildReportsResponse {
    #[serde(default)]
    pub data: StatsReport,
    #[serde(default)]
    pub page_info: StatsPageInfo,
}

impl BuildReportsResponse {
    pub fn builder() -> BuildReportsResponseBuilder {
        <BuildReportsResponseBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct BuildReportsResponseBuilder {
    data: Option<StatsReport>,
    page_info: Option<StatsPageInfo>,
}

impl BuildReportsResponseBuilder {
    pub fn data(mut self, value: StatsReport) -> Self {
        self.data = Some(value);
        self
    }

    pub fn page_info(mut self, value: StatsPageInfo) -> Self {
        self.page_info = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`BuildReportsResponse`].
    /// This method will fail if any of the following fields are not set:
    /// - [`data`](BuildReportsResponseBuilder::data)
    /// - [`page_info`](BuildReportsResponseBuilder::page_info)
    pub fn build(self) -> Result<BuildReportsResponse, BuildError> {
        Ok(BuildReportsResponse {
            data: self.data.ok_or_else(|| BuildError::missing_field("data"))?,
            page_info: self
                .page_info
                .ok_or_else(|| BuildError::missing_field("page_info"))?,
        })
    }
}
