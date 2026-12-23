pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct CancelInvoicesRequest {
    /// How to cancel the invoice: `void`, `uncollectible`, or `close`.
    pub cancellation_mode: CancelInvoicesRequestCancellationMode,
}

impl CancelInvoicesRequest {
    pub fn builder() -> CancelInvoicesRequestBuilder {
        <CancelInvoicesRequestBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct CancelInvoicesRequestBuilder {
    cancellation_mode: Option<CancelInvoicesRequestCancellationMode>,
}

impl CancelInvoicesRequestBuilder {
    pub fn cancellation_mode(mut self, value: CancelInvoicesRequestCancellationMode) -> Self {
        self.cancellation_mode = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`CancelInvoicesRequest`].
    /// This method will fail if any of the following fields are not set:
    /// - [`cancellation_mode`](CancelInvoicesRequestBuilder::cancellation_mode)
    pub fn build(self) -> Result<CancelInvoicesRequest, BuildError> {
        Ok(CancelInvoicesRequest {
            cancellation_mode: self
                .cancellation_mode
                .ok_or_else(|| BuildError::missing_field("cancellation_mode"))?,
        })
    }
}
