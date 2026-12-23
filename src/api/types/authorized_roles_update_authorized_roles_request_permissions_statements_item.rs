pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct UpdateAuthorizedRolesRequestPermissionsStatementsItem {
    /// Permission actions covered by this statement, for example `company:basic:read`. A role can hold the actions `GET /api_keys/permissions` marks `allowed_on_role`.
    #[serde(default)]
    pub actions: Vec<String>,
    /// Whether the actions are granted (`true`) or denied (`false`).
    #[serde(default)]
    pub grant: bool,
    /// Resources the statement applies to: the account (`biz_` ID), or a product (`biz_…|prod_…`), app (`biz_…|app_…`), or experience (`biz_…|prod_…|exp_…`) in it. Use `*` for the product, app, or experience ID to match all of them. Defaults to the role's account.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub resources: Option<Vec<String>>,
}

impl UpdateAuthorizedRolesRequestPermissionsStatementsItem {
    pub fn builder() -> UpdateAuthorizedRolesRequestPermissionsStatementsItemBuilder {
        <UpdateAuthorizedRolesRequestPermissionsStatementsItemBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct UpdateAuthorizedRolesRequestPermissionsStatementsItemBuilder {
    actions: Option<Vec<String>>,
    grant: Option<bool>,
    resources: Option<Vec<String>>,
}

impl UpdateAuthorizedRolesRequestPermissionsStatementsItemBuilder {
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

    /// Consumes the builder and constructs a [`UpdateAuthorizedRolesRequestPermissionsStatementsItem`].
    /// This method will fail if any of the following fields are not set:
    /// - [`actions`](UpdateAuthorizedRolesRequestPermissionsStatementsItemBuilder::actions)
    /// - [`grant`](UpdateAuthorizedRolesRequestPermissionsStatementsItemBuilder::grant)
    pub fn build(
        self,
    ) -> Result<UpdateAuthorizedRolesRequestPermissionsStatementsItem, BuildError> {
        Ok(UpdateAuthorizedRolesRequestPermissionsStatementsItem {
            actions: self
                .actions
                .ok_or_else(|| BuildError::missing_field("actions"))?,
            grant: self
                .grant
                .ok_or_else(|| BuildError::missing_field("grant"))?,
            resources: self.resources,
        })
    }
}
