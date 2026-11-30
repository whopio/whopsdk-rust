pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct IdentityAccessTokensResponse {
    /// When the identity token expires, as an ISO 8601 timestamp.
    #[serde(default)]
    #[serde(with = "crate::core::flexible_datetime::offset")]
    pub expires_at: DateTime<FixedOffset>,
    /// The identity token, a signed JWT. Send it to the service named in `audience`.
    #[serde(default)]
    pub token: String,
}

impl IdentityAccessTokensResponse {
    pub fn builder() -> IdentityAccessTokensResponseBuilder {
        <IdentityAccessTokensResponseBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct IdentityAccessTokensResponseBuilder {
    expires_at: Option<DateTime<FixedOffset>>,
    token: Option<String>,
}

impl IdentityAccessTokensResponseBuilder {
    pub fn expires_at(mut self, value: DateTime<FixedOffset>) -> Self {
        self.expires_at = Some(value);
        self
    }

    pub fn token(mut self, value: impl Into<String>) -> Self {
        self.token = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`IdentityAccessTokensResponse`].
    /// This method will fail if any of the following fields are not set:
    /// - [`expires_at`](IdentityAccessTokensResponseBuilder::expires_at)
    /// - [`token`](IdentityAccessTokensResponseBuilder::token)
    pub fn build(self) -> Result<IdentityAccessTokensResponse, BuildError> {
        Ok(IdentityAccessTokensResponse {
            expires_at: self
                .expires_at
                .ok_or_else(|| BuildError::missing_field("expires_at"))?,
            token: self
                .token
                .ok_or_else(|| BuildError::missing_field("token"))?,
        })
    }
}
