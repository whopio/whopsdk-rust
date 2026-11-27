pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct PartnerRevenueLinesReportsResponse {
    #[serde(default)]
    pub data: PartnerRevenueLinesReportsResponseData,
    #[serde(default)]
    pub page_info: PartnerRevenueLinesReportsResponsePageInfo,
}

impl PartnerRevenueLinesReportsResponse {
    pub fn builder() -> PartnerRevenueLinesReportsResponseBuilder {
        <PartnerRevenueLinesReportsResponseBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct PartnerRevenueLinesReportsResponseBuilder {
    data: Option<PartnerRevenueLinesReportsResponseData>,
    page_info: Option<PartnerRevenueLinesReportsResponsePageInfo>,
}

impl PartnerRevenueLinesReportsResponseBuilder {
    pub fn data(mut self, value: PartnerRevenueLinesReportsResponseData) -> Self {
        self.data = Some(value);
        self
    }

    pub fn page_info(mut self, value: PartnerRevenueLinesReportsResponsePageInfo) -> Self {
        self.page_info = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`PartnerRevenueLinesReportsResponse`].
    /// This method will fail if any of the following fields are not set:
    /// - [`data`](PartnerRevenueLinesReportsResponseBuilder::data)
    /// - [`page_info`](PartnerRevenueLinesReportsResponseBuilder::page_info)
    pub fn build(self) -> Result<PartnerRevenueLinesReportsResponse, BuildError> {
        Ok(PartnerRevenueLinesReportsResponse {
            data: self.data.ok_or_else(|| BuildError::missing_field("data"))?,
            page_info: self
                .page_info
                .ok_or_else(|| BuildError::missing_field("page_info"))?,
        })
    }
}
