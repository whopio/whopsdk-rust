pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct RemoveCoHostLivestreamsRequest {
    /// User ID, prefixed `user_`.
    #[serde(default)]
    pub user_id: String,
}

impl RemoveCoHostLivestreamsRequest {
    pub fn builder() -> RemoveCoHostLivestreamsRequestBuilder {
        <RemoveCoHostLivestreamsRequestBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct RemoveCoHostLivestreamsRequestBuilder {
    user_id: Option<String>,
}

impl RemoveCoHostLivestreamsRequestBuilder {
    pub fn user_id(mut self, value: impl Into<String>) -> Self {
        self.user_id = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`RemoveCoHostLivestreamsRequest`].
    /// This method will fail if any of the following fields are not set:
    /// - [`user_id`](RemoveCoHostLivestreamsRequestBuilder::user_id)
    pub fn build(self) -> Result<RemoveCoHostLivestreamsRequest, BuildError> {
        Ok(RemoveCoHostLivestreamsRequest {
            user_id: self
                .user_id
                .ok_or_else(|| BuildError::missing_field("user_id"))?,
        })
    }
}
