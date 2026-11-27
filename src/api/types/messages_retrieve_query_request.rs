pub use crate::prelude::*;

/// Query parameters for retrieve
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct MessagesRetrieveQueryRequest {
    /// Include the full replied-to message. Nested replies are not included.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub include_replying_to_message: Option<bool>,
}

impl MessagesRetrieveQueryRequest {
    pub fn builder() -> MessagesRetrieveQueryRequestBuilder {
        <MessagesRetrieveQueryRequestBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct MessagesRetrieveQueryRequestBuilder {
    include_replying_to_message: Option<bool>,
}

impl MessagesRetrieveQueryRequestBuilder {
    pub fn include_replying_to_message(mut self, value: bool) -> Self {
        self.include_replying_to_message = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`MessagesRetrieveQueryRequest`].
    pub fn build(self) -> Result<MessagesRetrieveQueryRequest, BuildError> {
        Ok(MessagesRetrieveQueryRequest {
            include_replying_to_message: self.include_replying_to_message,
        })
    }
}
