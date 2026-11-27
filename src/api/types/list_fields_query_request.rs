pub use crate::prelude::*;

/// Query parameters for listFields
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct ListFieldsQueryRequest {
    /// The account to list fields for. Defaults to the account the request is acting for.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub account_id: Option<String>,
}

impl ListFieldsQueryRequest {
    pub fn builder() -> ListFieldsQueryRequestBuilder {
        <ListFieldsQueryRequestBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct ListFieldsQueryRequestBuilder {
    account_id: Option<String>,
}

impl ListFieldsQueryRequestBuilder {
    pub fn account_id(mut self, value: impl Into<String>) -> Self {
        self.account_id = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`ListFieldsQueryRequest`].
    pub fn build(self) -> Result<ListFieldsQueryRequest, BuildError> {
        Ok(ListFieldsQueryRequest {
            account_id: self.account_id,
        })
    }
}
