pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct TeamMemberManager {
    /// The manager's team member ID, starting with `ausr_` or `mber_`; treat it as opaque.
    #[serde(default)]
    pub id: String,
    /// The first and last name on the manager's approved identity verification, set only when the manager has no profile name. Returned to the account's own API key when listing a partner account's team. `null` when the manager has a profile name or no approved verification, and for other callers.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub legal_name: Option<String>,
    /// The name of the team this manager leads, up to 64 characters. `null` when the team has no name.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub team_name: Option<String>,
    /// The user behind the manager's team membership.
    #[serde(default)]
    pub user: UserSummary,
}

impl TeamMemberManager {
    pub fn builder() -> TeamMemberManagerBuilder {
        <TeamMemberManagerBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct TeamMemberManagerBuilder {
    id: Option<String>,
    legal_name: Option<String>,
    team_name: Option<String>,
    user: Option<UserSummary>,
}

impl TeamMemberManagerBuilder {
    pub fn id(mut self, value: impl Into<String>) -> Self {
        self.id = Some(value.into());
        self
    }

    pub fn legal_name(mut self, value: impl Into<String>) -> Self {
        self.legal_name = Some(value.into());
        self
    }

    pub fn team_name(mut self, value: impl Into<String>) -> Self {
        self.team_name = Some(value.into());
        self
    }

    pub fn user(mut self, value: UserSummary) -> Self {
        self.user = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`TeamMemberManager`].
    /// This method will fail if any of the following fields are not set:
    /// - [`id`](TeamMemberManagerBuilder::id)
    /// - [`user`](TeamMemberManagerBuilder::user)
    pub fn build(self) -> Result<TeamMemberManager, BuildError> {
        Ok(TeamMemberManager {
            id: self.id.ok_or_else(|| BuildError::missing_field("id"))?,
            legal_name: self.legal_name,
            team_name: self.team_name,
            user: self.user.ok_or_else(|| BuildError::missing_field("user"))?,
        })
    }
}
