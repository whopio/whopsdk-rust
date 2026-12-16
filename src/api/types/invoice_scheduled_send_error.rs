pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct InvoiceScheduledSendError {
    /// Code for the failed send.
    #[serde(default)]
    pub code: String,
    /// Why the send failed, in the language of the request.
    #[serde(default)]
    pub message: String,
}

impl InvoiceScheduledSendError {
    pub fn builder() -> InvoiceScheduledSendErrorBuilder {
        <InvoiceScheduledSendErrorBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct InvoiceScheduledSendErrorBuilder {
    code: Option<String>,
    message: Option<String>,
}

impl InvoiceScheduledSendErrorBuilder {
    pub fn code(mut self, value: impl Into<String>) -> Self {
        self.code = Some(value.into());
        self
    }

    pub fn message(mut self, value: impl Into<String>) -> Self {
        self.message = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`InvoiceScheduledSendError`].
    /// This method will fail if any of the following fields are not set:
    /// - [`code`](InvoiceScheduledSendErrorBuilder::code)
    /// - [`message`](InvoiceScheduledSendErrorBuilder::message)
    pub fn build(self) -> Result<InvoiceScheduledSendError, BuildError> {
        Ok(InvoiceScheduledSendError {
            code: self.code.ok_or_else(|| BuildError::missing_field("code"))?,
            message: self
                .message
                .ok_or_else(|| BuildError::missing_field("message"))?,
        })
    }
}
