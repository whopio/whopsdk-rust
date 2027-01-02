pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct ListOidcTrustsResponse {
    #[serde(default)]
    pub data: Vec<OidcTrust>,
    #[serde(default)]
    pub page_info: ListOidcTrustsResponsePageInfo,
}

impl ListOidcTrustsResponse {
    pub fn builder() -> ListOidcTrustsResponseBuilder {
        <ListOidcTrustsResponseBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct ListOidcTrustsResponseBuilder {
    data: Option<Vec<OidcTrust>>,
    page_info: Option<ListOidcTrustsResponsePageInfo>,
}

impl ListOidcTrustsResponseBuilder {
    pub fn data(mut self, value: Vec<OidcTrust>) -> Self {
        self.data = Some(value);
        self
    }

    pub fn page_info(mut self, value: ListOidcTrustsResponsePageInfo) -> Self {
        self.page_info = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`ListOidcTrustsResponse`].
    /// This method will fail if any of the following fields are not set:
    /// - [`data`](ListOidcTrustsResponseBuilder::data)
    /// - [`page_info`](ListOidcTrustsResponseBuilder::page_info)
    pub fn build(self) -> Result<ListOidcTrustsResponse, BuildError> {
        Ok(ListOidcTrustsResponse {
            data: self.data.ok_or_else(|| BuildError::missing_field("data"))?,
            page_info: self
                .page_info
                .ok_or_else(|| BuildError::missing_field("page_info"))?,
        })
    }
}
