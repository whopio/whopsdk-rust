pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct SearchMessagesResponse {
    #[serde(default)]
    pub data: Vec<ChatMessage>,
    #[serde(default)]
    pub page_info: SearchMessagesResponsePageInfo,
}

impl SearchMessagesResponse {
    pub fn builder() -> SearchMessagesResponseBuilder {
        <SearchMessagesResponseBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct SearchMessagesResponseBuilder {
    data: Option<Vec<ChatMessage>>,
    page_info: Option<SearchMessagesResponsePageInfo>,
}

impl SearchMessagesResponseBuilder {
    pub fn data(mut self, value: Vec<ChatMessage>) -> Self {
        self.data = Some(value);
        self
    }

    pub fn page_info(mut self, value: SearchMessagesResponsePageInfo) -> Self {
        self.page_info = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`SearchMessagesResponse`].
    /// This method will fail if any of the following fields are not set:
    /// - [`data`](SearchMessagesResponseBuilder::data)
    /// - [`page_info`](SearchMessagesResponseBuilder::page_info)
    pub fn build(self) -> Result<SearchMessagesResponse, BuildError> {
        Ok(SearchMessagesResponse {
            data: self.data.ok_or_else(|| BuildError::missing_field("data"))?,
            page_info: self
                .page_info
                .ok_or_else(|| BuildError::missing_field("page_info"))?,
        })
    }
}
