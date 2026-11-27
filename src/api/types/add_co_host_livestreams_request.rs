pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct AddCoHostLivestreamsRequest {
    /// User ID, prefixed `user_`. The user needs access to the livestream.
    #[serde(default)]
    pub user_id: String,
}

impl AddCoHostLivestreamsRequest {
    pub fn builder() -> AddCoHostLivestreamsRequestBuilder {
        <AddCoHostLivestreamsRequestBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct AddCoHostLivestreamsRequestBuilder {
    user_id: Option<String>,
}

impl AddCoHostLivestreamsRequestBuilder {
    pub fn user_id(mut self, value: impl Into<String>) -> Self {
        self.user_id = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`AddCoHostLivestreamsRequest`].
    /// This method will fail if any of the following fields are not set:
    /// - [`user_id`](AddCoHostLivestreamsRequestBuilder::user_id)
    pub fn build(self) -> Result<AddCoHostLivestreamsRequest, BuildError> {
        Ok(AddCoHostLivestreamsRequest {
            user_id: self
                .user_id
                .ok_or_else(|| BuildError::missing_field("user_id"))?,
        })
    }
}
