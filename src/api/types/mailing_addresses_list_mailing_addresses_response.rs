pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct ListMailingAddressesResponse {
    #[serde(default)]
    pub data: Vec<MailingAddress>,
    #[serde(default)]
    pub page_info: ListMailingAddressesResponsePageInfo,
}

impl ListMailingAddressesResponse {
    pub fn builder() -> ListMailingAddressesResponseBuilder {
        <ListMailingAddressesResponseBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct ListMailingAddressesResponseBuilder {
    data: Option<Vec<MailingAddress>>,
    page_info: Option<ListMailingAddressesResponsePageInfo>,
}

impl ListMailingAddressesResponseBuilder {
    pub fn data(mut self, value: Vec<MailingAddress>) -> Self {
        self.data = Some(value);
        self
    }

    pub fn page_info(mut self, value: ListMailingAddressesResponsePageInfo) -> Self {
        self.page_info = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`ListMailingAddressesResponse`].
    /// This method will fail if any of the following fields are not set:
    /// - [`data`](ListMailingAddressesResponseBuilder::data)
    /// - [`page_info`](ListMailingAddressesResponseBuilder::page_info)
    pub fn build(self) -> Result<ListMailingAddressesResponse, BuildError> {
        Ok(ListMailingAddressesResponse {
            data: self.data.ok_or_else(|| BuildError::missing_field("data"))?,
            page_info: self
                .page_info
                .ok_or_else(|| BuildError::missing_field("page_info"))?,
        })
    }
}
