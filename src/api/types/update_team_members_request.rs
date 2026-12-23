pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct UpdateTeamMembersRequest {
    /// The custom role to grant, prefixed `aurl_`. Mutually exclusive with `role`. The caller must be allowed to assign custom roles on the account. An OAuth token needs the `member:role:update` scope. Account API keys cannot send it.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub authorized_role_id: Option<String>,
    /// The member's share of the business's partner payouts, as a percent from 0 to 100. Cannot exceed the share of the member they report to or fall below any of their direct reports. A member with no manager can hold up to 100. May be sent without `role`. An OAuth token needs the `member:payout_share:update` scope. Account API keys cannot send it.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers::option")]
    pub partner_org_payout_percentage: Option<f64>,
    /// The ID of the team member this member reports to, starting with `ausr_` or `mber_`. Treat it as opaque. The caller must be allowed to edit every reporting line on the account, or be above the member. An OAuth token needs the `member:reports_to:update` scope. Account API keys cannot send it. May be sent without `role`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reports_to_id: Option<String>,
    /// The system role to grant. Send `authorized_role_id` instead to grant a custom role. The Partner role provides view-only access. An OAuth token needs the `member:role:update` scope.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub role: Option<UpdateTeamMembersRequestRole>,
    /// The name of the team this member leads, up to 64 characters. Blank or `null` removes it. The caller must be the account owner, the member, or above the member. May be sent without `role`. An OAuth token needs the `member:team_name:update` scope. Account API keys cannot send it.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub team_name: Option<String>,
}

impl UpdateTeamMembersRequest {
    pub fn builder() -> UpdateTeamMembersRequestBuilder {
        <UpdateTeamMembersRequestBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct UpdateTeamMembersRequestBuilder {
    authorized_role_id: Option<String>,
    partner_org_payout_percentage: Option<f64>,
    reports_to_id: Option<String>,
    role: Option<UpdateTeamMembersRequestRole>,
    team_name: Option<String>,
}

impl UpdateTeamMembersRequestBuilder {
    pub fn authorized_role_id(mut self, value: impl Into<String>) -> Self {
        self.authorized_role_id = Some(value.into());
        self
    }

    pub fn partner_org_payout_percentage(mut self, value: f64) -> Self {
        self.partner_org_payout_percentage = Some(value);
        self
    }

    pub fn reports_to_id(mut self, value: impl Into<String>) -> Self {
        self.reports_to_id = Some(value.into());
        self
    }

    pub fn role(mut self, value: UpdateTeamMembersRequestRole) -> Self {
        self.role = Some(value);
        self
    }

    pub fn team_name(mut self, value: impl Into<String>) -> Self {
        self.team_name = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`UpdateTeamMembersRequest`].
    pub fn build(self) -> Result<UpdateTeamMembersRequest, BuildError> {
        Ok(UpdateTeamMembersRequest {
            authorized_role_id: self.authorized_role_id,
            partner_org_payout_percentage: self.partner_org_payout_percentage,
            reports_to_id: self.reports_to_id,
            role: self.role,
            team_name: self.team_name,
        })
    }
}
