pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct ListArticlesResponse {
    #[serde(default)]
    pub data: Vec<Article>,
    #[serde(default)]
    pub page_info: ListArticlesResponsePageInfo,
}

impl ListArticlesResponse {
    pub fn builder() -> ListArticlesResponseBuilder {
        <ListArticlesResponseBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct ListArticlesResponseBuilder {
    data: Option<Vec<Article>>,
    page_info: Option<ListArticlesResponsePageInfo>,
}

impl ListArticlesResponseBuilder {
    pub fn data(mut self, value: Vec<Article>) -> Self {
        self.data = Some(value);
        self
    }

    pub fn page_info(mut self, value: ListArticlesResponsePageInfo) -> Self {
        self.page_info = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`ListArticlesResponse`].
    /// This method will fail if any of the following fields are not set:
    /// - [`data`](ListArticlesResponseBuilder::data)
    /// - [`page_info`](ListArticlesResponseBuilder::page_info)
    pub fn build(self) -> Result<ListArticlesResponse, BuildError> {
        Ok(ListArticlesResponse {
            data: self.data.ok_or_else(|| BuildError::missing_field("data"))?,
            page_info: self
                .page_info
                .ok_or_else(|| BuildError::missing_field("page_info"))?,
        })
    }
}
