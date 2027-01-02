pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct ListAssumableRolesOidcTrustsResponse {
    #[serde(default)]
    pub data: Vec<OidcTrustAssumableRole>,
    #[serde(default)]
    pub page_info: ListAssumableRolesOidcTrustsResponsePageInfo,
}

impl ListAssumableRolesOidcTrustsResponse {
    pub fn builder() -> ListAssumableRolesOidcTrustsResponseBuilder {
        <ListAssumableRolesOidcTrustsResponseBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct ListAssumableRolesOidcTrustsResponseBuilder {
    data: Option<Vec<OidcTrustAssumableRole>>,
    page_info: Option<ListAssumableRolesOidcTrustsResponsePageInfo>,
}

impl ListAssumableRolesOidcTrustsResponseBuilder {
    pub fn data(mut self, value: Vec<OidcTrustAssumableRole>) -> Self {
        self.data = Some(value);
        self
    }

    pub fn page_info(mut self, value: ListAssumableRolesOidcTrustsResponsePageInfo) -> Self {
        self.page_info = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`ListAssumableRolesOidcTrustsResponse`].
    /// This method will fail if any of the following fields are not set:
    /// - [`data`](ListAssumableRolesOidcTrustsResponseBuilder::data)
    /// - [`page_info`](ListAssumableRolesOidcTrustsResponseBuilder::page_info)
    pub fn build(self) -> Result<ListAssumableRolesOidcTrustsResponse, BuildError> {
        Ok(ListAssumableRolesOidcTrustsResponse {
            data: self.data.ok_or_else(|| BuildError::missing_field("data"))?,
            page_info: self
                .page_info
                .ok_or_else(|| BuildError::missing_field("page_info"))?,
        })
    }
}
