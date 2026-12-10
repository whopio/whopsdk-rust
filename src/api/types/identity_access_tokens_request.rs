pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct IdentityAccessTokensRequest {
    /// The service that verifies the token, as that service names itself. It becomes the `aud` claim. The service must reject a token with another audience. It must be a URL or a hostname, such as `https://database.example.com` or `sts.amazonaws.com`.
    #[serde(default)]
    pub audience: String,
    /// The permissions that the token lists in its `permissions` claim, such as `stats:read`. Your credential must hold each one on `resource_id`. Send it together with `resource_id`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub permissions: Option<Vec<String>>,
    /// The resource that the token names in its `resource_id` claim: an account (`biz_`), product (`prod_`), experience (`exp_`), or app (`app_`). Send it together with `permissions`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub resource_id: Option<String>,
}

impl IdentityAccessTokensRequest {
    pub fn builder() -> IdentityAccessTokensRequestBuilder {
        <IdentityAccessTokensRequestBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct IdentityAccessTokensRequestBuilder {
    audience: Option<String>,
    permissions: Option<Vec<String>>,
    resource_id: Option<String>,
}

impl IdentityAccessTokensRequestBuilder {
    pub fn audience(mut self, value: impl Into<String>) -> Self {
        self.audience = Some(value.into());
        self
    }

    pub fn permissions(mut self, value: Vec<String>) -> Self {
        self.permissions = Some(value);
        self
    }

    pub fn resource_id(mut self, value: impl Into<String>) -> Self {
        self.resource_id = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`IdentityAccessTokensRequest`].
    /// This method will fail if any of the following fields are not set:
    /// - [`audience`](IdentityAccessTokensRequestBuilder::audience)
    pub fn build(self) -> Result<IdentityAccessTokensRequest, BuildError> {
        Ok(IdentityAccessTokensRequest {
            audience: self
                .audience
                .ok_or_else(|| BuildError::missing_field("audience"))?,
            permissions: self.permissions,
            resource_id: self.resource_id,
        })
    }
}
