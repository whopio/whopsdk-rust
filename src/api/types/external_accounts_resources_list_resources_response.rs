pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct ListResourcesResponse {
    #[serde(default)]
    pub data: Vec<ExternalAccountResource>,
    #[serde(default)]
    pub page_info: HashMap<String, serde_json::Value>,
}

impl ListResourcesResponse {
    pub fn builder() -> ListResourcesResponseBuilder {
        <ListResourcesResponseBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct ListResourcesResponseBuilder {
    data: Option<Vec<ExternalAccountResource>>,
    page_info: Option<HashMap<String, serde_json::Value>>,
}

impl ListResourcesResponseBuilder {
    pub fn data(mut self, value: Vec<ExternalAccountResource>) -> Self {
        self.data = Some(value);
        self
    }

    pub fn page_info(mut self, value: HashMap<String, serde_json::Value>) -> Self {
        self.page_info = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`ListResourcesResponse`].
    /// This method will fail if any of the following fields are not set:
    /// - [`data`](ListResourcesResponseBuilder::data)
    /// - [`page_info`](ListResourcesResponseBuilder::page_info)
    pub fn build(self) -> Result<ListResourcesResponse, BuildError> {
        Ok(ListResourcesResponse {
            data: self.data.ok_or_else(|| BuildError::missing_field("data"))?,
            page_info: self
                .page_info
                .ok_or_else(|| BuildError::missing_field("page_info"))?,
        })
    }
}
