pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct OidcTrustAssumableRole {
    /// `true` when you can grant the role's permissions, so you can link it to a trust. `false` for a role listed only because a trust already links it.
    #[serde(default)]
    pub grantable: bool,
    /// Role ID, prefixed `aurl_`. Pass it in a trust's `assumable_role_ids`, and as `role_id` when exchanging a token.
    #[serde(default)]
    pub id: String,
    /// The role's name.
    #[serde(default)]
    pub name: String,
}

impl OidcTrustAssumableRole {
    pub fn builder() -> OidcTrustAssumableRoleBuilder {
        <OidcTrustAssumableRoleBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct OidcTrustAssumableRoleBuilder {
    grantable: Option<bool>,
    id: Option<String>,
    name: Option<String>,
}

impl OidcTrustAssumableRoleBuilder {
    pub fn grantable(mut self, value: bool) -> Self {
        self.grantable = Some(value);
        self
    }

    pub fn id(mut self, value: impl Into<String>) -> Self {
        self.id = Some(value.into());
        self
    }

    pub fn name(mut self, value: impl Into<String>) -> Self {
        self.name = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`OidcTrustAssumableRole`].
    /// This method will fail if any of the following fields are not set:
    /// - [`grantable`](OidcTrustAssumableRoleBuilder::grantable)
    /// - [`id`](OidcTrustAssumableRoleBuilder::id)
    /// - [`name`](OidcTrustAssumableRoleBuilder::name)
    pub fn build(self) -> Result<OidcTrustAssumableRole, BuildError> {
        Ok(OidcTrustAssumableRole {
            grantable: self
                .grantable
                .ok_or_else(|| BuildError::missing_field("grantable"))?,
            id: self.id.ok_or_else(|| BuildError::missing_field("id"))?,
            name: self.name.ok_or_else(|| BuildError::missing_field("name"))?,
        })
    }
}
