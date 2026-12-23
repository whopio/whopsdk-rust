pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct ListAuthorizedRolesResponse {
    #[serde(default)]
    pub data: Vec<AuthorizedRole>,
    #[serde(default)]
    pub page_info: ListAuthorizedRolesResponsePageInfo,
}

impl ListAuthorizedRolesResponse {
    pub fn builder() -> ListAuthorizedRolesResponseBuilder {
        <ListAuthorizedRolesResponseBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct ListAuthorizedRolesResponseBuilder {
    data: Option<Vec<AuthorizedRole>>,
    page_info: Option<ListAuthorizedRolesResponsePageInfo>,
}

impl ListAuthorizedRolesResponseBuilder {
    pub fn data(mut self, value: Vec<AuthorizedRole>) -> Self {
        self.data = Some(value);
        self
    }

    pub fn page_info(mut self, value: ListAuthorizedRolesResponsePageInfo) -> Self {
        self.page_info = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`ListAuthorizedRolesResponse`].
    /// This method will fail if any of the following fields are not set:
    /// - [`data`](ListAuthorizedRolesResponseBuilder::data)
    /// - [`page_info`](ListAuthorizedRolesResponseBuilder::page_info)
    pub fn build(self) -> Result<ListAuthorizedRolesResponse, BuildError> {
        Ok(ListAuthorizedRolesResponse {
            data: self.data.ok_or_else(|| BuildError::missing_field("data"))?,
            page_info: self
                .page_info
                .ok_or_else(|| BuildError::missing_field("page_info"))?,
        })
    }
}
