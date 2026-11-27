pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct WithdrawResolutionCenterCasesRequest {
    /// Why you are withdrawing the case, recorded on the case timeline where the merchant can read it. Without one, the timeline says the customer withdrew.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub message: Option<String>,
}

impl WithdrawResolutionCenterCasesRequest {
    pub fn builder() -> WithdrawResolutionCenterCasesRequestBuilder {
        <WithdrawResolutionCenterCasesRequestBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct WithdrawResolutionCenterCasesRequestBuilder {
    message: Option<String>,
}

impl WithdrawResolutionCenterCasesRequestBuilder {
    pub fn message(mut self, value: impl Into<String>) -> Self {
        self.message = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`WithdrawResolutionCenterCasesRequest`].
    pub fn build(self) -> Result<WithdrawResolutionCenterCasesRequest, BuildError> {
        Ok(WithdrawResolutionCenterCasesRequest {
            message: self.message,
        })
    }
}
