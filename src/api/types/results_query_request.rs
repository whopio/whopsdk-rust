pub use crate::prelude::*;

/// Query parameters for results
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct ResultsQueryRequest {
    /// Owning account ID. Required when `id` is a flag key, optional for an `expt_` ID.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub account_id: Option<String>,
    /// Start of the reporting window, as an ISO 8601 date or timestamp. Defaults to the experiment's start date.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub from: Option<String>,
    /// End of the reporting window, as an ISO 8601 date or timestamp. Defaults to today.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub to: Option<String>,
}

impl ResultsQueryRequest {
    pub fn builder() -> ResultsQueryRequestBuilder {
        <ResultsQueryRequestBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct ResultsQueryRequestBuilder {
    account_id: Option<String>,
    from: Option<String>,
    to: Option<String>,
}

impl ResultsQueryRequestBuilder {
    pub fn account_id(mut self, value: impl Into<String>) -> Self {
        self.account_id = Some(value.into());
        self
    }

    pub fn from(mut self, value: impl Into<String>) -> Self {
        self.from = Some(value.into());
        self
    }

    pub fn to(mut self, value: impl Into<String>) -> Self {
        self.to = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`ResultsQueryRequest`].
    pub fn build(self) -> Result<ResultsQueryRequest, BuildError> {
        Ok(ResultsQueryRequest {
            account_id: self.account_id,
            from: self.from,
            to: self.to,
        })
    }
}
