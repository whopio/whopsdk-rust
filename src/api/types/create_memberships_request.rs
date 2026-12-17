pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct CreateMembershipsRequest {
    /// The ID of the user to add, prefixed `user_`. The user must already be a member of the variant's account.
    #[serde(default)]
    pub user_id: String,
    /// The ID of the free variant to grant, prefixed `plan_`. Its initial and renewal prices must both be zero.
    #[serde(default)]
    pub variant_id: String,
}

impl CreateMembershipsRequest {
    pub fn builder() -> CreateMembershipsRequestBuilder {
        <CreateMembershipsRequestBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct CreateMembershipsRequestBuilder {
    user_id: Option<String>,
    variant_id: Option<String>,
}

impl CreateMembershipsRequestBuilder {
    pub fn user_id(mut self, value: impl Into<String>) -> Self {
        self.user_id = Some(value.into());
        self
    }

    pub fn variant_id(mut self, value: impl Into<String>) -> Self {
        self.variant_id = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`CreateMembershipsRequest`].
    /// This method will fail if any of the following fields are not set:
    /// - [`user_id`](CreateMembershipsRequestBuilder::user_id)
    /// - [`variant_id`](CreateMembershipsRequestBuilder::variant_id)
    pub fn build(self) -> Result<CreateMembershipsRequest, BuildError> {
        Ok(CreateMembershipsRequest {
            user_id: self
                .user_id
                .ok_or_else(|| BuildError::missing_field("user_id"))?,
            variant_id: self
                .variant_id
                .ok_or_else(|| BuildError::missing_field("variant_id"))?,
        })
    }
}
