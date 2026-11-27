pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct PermissionGrant {
    /// The permission action.
    pub action: PermissionAction,
    /// Whether the action is granted on the resource.
    #[serde(default)]
    pub granted: bool,
}

impl PermissionGrant {
    pub fn builder() -> PermissionGrantBuilder {
        <PermissionGrantBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct PermissionGrantBuilder {
    action: Option<PermissionAction>,
    granted: Option<bool>,
}

impl PermissionGrantBuilder {
    pub fn action(mut self, value: PermissionAction) -> Self {
        self.action = Some(value);
        self
    }

    pub fn granted(mut self, value: bool) -> Self {
        self.granted = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`PermissionGrant`].
    /// This method will fail if any of the following fields are not set:
    /// - [`action`](PermissionGrantBuilder::action)
    /// - [`granted`](PermissionGrantBuilder::granted)
    pub fn build(self) -> Result<PermissionGrant, BuildError> {
        Ok(PermissionGrant {
            action: self
                .action
                .ok_or_else(|| BuildError::missing_field("action"))?,
            granted: self
                .granted
                .ok_or_else(|| BuildError::missing_field("granted"))?,
        })
    }
}
