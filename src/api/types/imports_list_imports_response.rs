pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct ListImportsResponse {
    #[serde(default)]
    pub data: Vec<Import>,
    #[serde(default)]
    pub page_info: ListImportsResponsePageInfo,
}

impl ListImportsResponse {
    pub fn builder() -> ListImportsResponseBuilder {
        <ListImportsResponseBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct ListImportsResponseBuilder {
    data: Option<Vec<Import>>,
    page_info: Option<ListImportsResponsePageInfo>,
}

impl ListImportsResponseBuilder {
    pub fn data(mut self, value: Vec<Import>) -> Self {
        self.data = Some(value);
        self
    }

    pub fn page_info(mut self, value: ListImportsResponsePageInfo) -> Self {
        self.page_info = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`ListImportsResponse`].
    /// This method will fail if any of the following fields are not set:
    /// - [`data`](ListImportsResponseBuilder::data)
    /// - [`page_info`](ListImportsResponseBuilder::page_info)
    pub fn build(self) -> Result<ListImportsResponse, BuildError> {
        Ok(ListImportsResponse {
            data: self.data.ok_or_else(|| BuildError::missing_field("data"))?,
            page_info: self
                .page_info
                .ok_or_else(|| BuildError::missing_field("page_info"))?,
        })
    }
}
