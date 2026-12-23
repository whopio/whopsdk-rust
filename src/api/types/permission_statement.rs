pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct PermissionStatement {
    #[serde(default)]
    pub actions: Vec<String>,
    /// Whether the actions are granted (`true`) or denied (`false`).
    #[serde(default)]
    pub grant: bool,
    #[serde(default)]
    pub resources: Vec<String>,
}

impl PermissionStatement {
    pub fn builder() -> PermissionStatementBuilder {
        <PermissionStatementBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct PermissionStatementBuilder {
    actions: Option<Vec<String>>,
    grant: Option<bool>,
    resources: Option<Vec<String>>,
}

impl PermissionStatementBuilder {
    pub fn actions(mut self, value: Vec<String>) -> Self {
        self.actions = Some(value);
        self
    }

    pub fn grant(mut self, value: bool) -> Self {
        self.grant = Some(value);
        self
    }

    pub fn resources(mut self, value: Vec<String>) -> Self {
        self.resources = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`PermissionStatement`].
    /// This method will fail if any of the following fields are not set:
    /// - [`actions`](PermissionStatementBuilder::actions)
    /// - [`grant`](PermissionStatementBuilder::grant)
    /// - [`resources`](PermissionStatementBuilder::resources)
    pub fn build(self) -> Result<PermissionStatement, BuildError> {
        Ok(PermissionStatement {
            actions: self
                .actions
                .ok_or_else(|| BuildError::missing_field("actions"))?,
            grant: self
                .grant
                .ok_or_else(|| BuildError::missing_field("grant"))?,
            resources: self
                .resources
                .ok_or_else(|| BuildError::missing_field("resources"))?,
        })
    }
}
