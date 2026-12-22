pub use crate::prelude::*;

/// Query parameters for retrieveCheckShares
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct RetrieveCheckSharesQueryRequest {
    /// The account to read. Defaults to the account the request is acting for.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub account_id: Option<String>,
}

impl RetrieveCheckSharesQueryRequest {
    pub fn builder() -> RetrieveCheckSharesQueryRequestBuilder {
        <RetrieveCheckSharesQueryRequestBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct RetrieveCheckSharesQueryRequestBuilder {
    account_id: Option<String>,
}

impl RetrieveCheckSharesQueryRequestBuilder {
    pub fn account_id(mut self, value: impl Into<String>) -> Self {
        self.account_id = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`RetrieveCheckSharesQueryRequest`].
    pub fn build(self) -> Result<RetrieveCheckSharesQueryRequest, BuildError> {
        Ok(RetrieveCheckSharesQueryRequest {
            account_id: self.account_id,
        })
    }
}
