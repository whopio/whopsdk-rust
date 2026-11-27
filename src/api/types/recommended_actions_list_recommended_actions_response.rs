pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct ListRecommendedActionsResponse {
    #[serde(default)]
    pub data: Vec<RecommendedAction>,
    #[serde(default)]
    pub page_info: ListRecommendedActionsResponsePageInfo,
}

impl ListRecommendedActionsResponse {
    pub fn builder() -> ListRecommendedActionsResponseBuilder {
        <ListRecommendedActionsResponseBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct ListRecommendedActionsResponseBuilder {
    data: Option<Vec<RecommendedAction>>,
    page_info: Option<ListRecommendedActionsResponsePageInfo>,
}

impl ListRecommendedActionsResponseBuilder {
    pub fn data(mut self, value: Vec<RecommendedAction>) -> Self {
        self.data = Some(value);
        self
    }

    pub fn page_info(mut self, value: ListRecommendedActionsResponsePageInfo) -> Self {
        self.page_info = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`ListRecommendedActionsResponse`].
    /// This method will fail if any of the following fields are not set:
    /// - [`data`](ListRecommendedActionsResponseBuilder::data)
    /// - [`page_info`](ListRecommendedActionsResponseBuilder::page_info)
    pub fn build(self) -> Result<ListRecommendedActionsResponse, BuildError> {
        Ok(ListRecommendedActionsResponse {
            data: self.data.ok_or_else(|| BuildError::missing_field("data"))?,
            page_info: self
                .page_info
                .ok_or_else(|| BuildError::missing_field("page_info"))?,
        })
    }
}
