pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct ListAiChatMessagesResponse {
    #[serde(default)]
    pub data: Vec<AiChatMessage>,
    #[serde(default)]
    pub page_info: ListAiChatMessagesResponsePageInfo,
}

impl ListAiChatMessagesResponse {
    pub fn builder() -> ListAiChatMessagesResponseBuilder {
        <ListAiChatMessagesResponseBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct ListAiChatMessagesResponseBuilder {
    data: Option<Vec<AiChatMessage>>,
    page_info: Option<ListAiChatMessagesResponsePageInfo>,
}

impl ListAiChatMessagesResponseBuilder {
    pub fn data(mut self, value: Vec<AiChatMessage>) -> Self {
        self.data = Some(value);
        self
    }

    pub fn page_info(mut self, value: ListAiChatMessagesResponsePageInfo) -> Self {
        self.page_info = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`ListAiChatMessagesResponse`].
    /// This method will fail if any of the following fields are not set:
    /// - [`data`](ListAiChatMessagesResponseBuilder::data)
    /// - [`page_info`](ListAiChatMessagesResponseBuilder::page_info)
    pub fn build(self) -> Result<ListAiChatMessagesResponse, BuildError> {
        Ok(ListAiChatMessagesResponse {
            data: self.data.ok_or_else(|| BuildError::missing_field("data"))?,
            page_info: self
                .page_info
                .ok_or_else(|| BuildError::missing_field("page_info"))?,
        })
    }
}
