pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct TeamMember {
    /// The account this membership belongs to.
    #[serde(default)]
    pub account: AccountParent,
    /// Custom role assigned to this member, or `null` when the member has a system role.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub authorized_role: Option<TeamMemberAuthorizedRole>,
    /// When the member joined the team or the invite was sent, as an ISO 8601 timestamp. A member who was a customer first keeps the date they were given their role.
    #[serde(default)]
    pub created_at: String,
    /// The member's email address. For an invite to an email with no Whop account yet, this is the invited address. Otherwise it is `null` unless the caller holds the `company:authorized_user:email:read` scope.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub email: Option<String>,
    /// Team member ID. Accepted members have an ID starting with `ausr_` or `mber_`, and pending invites one starting with `ausri_`. Treat it as opaque: both member prefixes are accepted wherever a team member ID is.
    #[serde(default)]
    pub id: String,
    /// Whether this member is an agent (app-controlled account) rather than a human team member. Always `false` for invites.
    #[serde(default)]
    pub is_agent: bool,
    /// Whether this member or invite has the view-only Partner role, directly or through a custom role based on it. A Partner can read only the account's basic details.
    #[serde(default)]
    pub is_partner: bool,
    /// The first and last name on the member's approved identity verification, set only when the member has no profile name. Returned to the account's own API key when listing or retrieving a partner account's team members. `null` when the member has a profile name or no approved verification, for invites, on write responses, and for other callers.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub legal_name: Option<String>,
    /// The member's share of the business's partner payouts, as a percent from 0 to 100. `null` until it is set, for invites, and for callers who cannot read shares. An OAuth token needs the `member:payout_share:update` scope.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers::option")]
    pub partner_org_payout_percentage: Option<f64>,
    /// How many team members report to this member, directly and at every level. `null` for invites.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reports: Option<TeamReports>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reports_to_chain: Option<Vec<TeamMemberManager>>,
    /// The ID of the team member this member reports to, starting with `ausr_` or `mber_`; treat it as opaque. `null` when the member reports to the business directly, and for invites.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reports_to_id: Option<String>,
    /// The member's role on the account. `custom` means a bespoke dashboard-managed role; the API can read but not grant it.
    pub role: TeamMemberRole,
    /// `joined` for accepted members, `pending` while the invite is pending.
    pub status: TeamMemberStatus,
    /// The name of the team this member leads, up to 64 characters. `null` when the team has no name, and for invites.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub team_name: Option<String>,
    /// When the membership was last updated, as an ISO 8601 timestamp.
    #[serde(default)]
    pub updated_at: String,
    /// The user behind this team membership. `null` for an invite sent to an email with no Whop account yet.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub user: Option<UserSummary>,
}

impl TeamMember {
    pub fn builder() -> TeamMemberBuilder {
        <TeamMemberBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct TeamMemberBuilder {
    account: Option<AccountParent>,
    authorized_role: Option<TeamMemberAuthorizedRole>,
    created_at: Option<String>,
    email: Option<String>,
    id: Option<String>,
    is_agent: Option<bool>,
    is_partner: Option<bool>,
    legal_name: Option<String>,
    partner_org_payout_percentage: Option<f64>,
    reports: Option<TeamReports>,
    reports_to_chain: Option<Vec<TeamMemberManager>>,
    reports_to_id: Option<String>,
    role: Option<TeamMemberRole>,
    status: Option<TeamMemberStatus>,
    team_name: Option<String>,
    updated_at: Option<String>,
    user: Option<UserSummary>,
}

impl TeamMemberBuilder {
    pub fn account(mut self, value: AccountParent) -> Self {
        self.account = Some(value);
        self
    }

    pub fn authorized_role(mut self, value: TeamMemberAuthorizedRole) -> Self {
        self.authorized_role = Some(value);
        self
    }

    pub fn created_at(mut self, value: impl Into<String>) -> Self {
        self.created_at = Some(value.into());
        self
    }

    pub fn email(mut self, value: impl Into<String>) -> Self {
        self.email = Some(value.into());
        self
    }

    pub fn id(mut self, value: impl Into<String>) -> Self {
        self.id = Some(value.into());
        self
    }

    pub fn is_agent(mut self, value: bool) -> Self {
        self.is_agent = Some(value);
        self
    }

    pub fn is_partner(mut self, value: bool) -> Self {
        self.is_partner = Some(value);
        self
    }

    pub fn legal_name(mut self, value: impl Into<String>) -> Self {
        self.legal_name = Some(value.into());
        self
    }

    pub fn partner_org_payout_percentage(mut self, value: f64) -> Self {
        self.partner_org_payout_percentage = Some(value);
        self
    }

    pub fn reports(mut self, value: TeamReports) -> Self {
        self.reports = Some(value);
        self
    }

    pub fn reports_to_chain(mut self, value: Vec<TeamMemberManager>) -> Self {
        self.reports_to_chain = Some(value);
        self
    }

    pub fn reports_to_id(mut self, value: impl Into<String>) -> Self {
        self.reports_to_id = Some(value.into());
        self
    }

    pub fn role(mut self, value: TeamMemberRole) -> Self {
        self.role = Some(value);
        self
    }

    pub fn status(mut self, value: TeamMemberStatus) -> Self {
        self.status = Some(value);
        self
    }

    pub fn team_name(mut self, value: impl Into<String>) -> Self {
        self.team_name = Some(value.into());
        self
    }

    pub fn updated_at(mut self, value: impl Into<String>) -> Self {
        self.updated_at = Some(value.into());
        self
    }

    pub fn user(mut self, value: UserSummary) -> Self {
        self.user = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`TeamMember`].
    /// This method will fail if any of the following fields are not set:
    /// - [`account`](TeamMemberBuilder::account)
    /// - [`created_at`](TeamMemberBuilder::created_at)
    /// - [`id`](TeamMemberBuilder::id)
    /// - [`is_agent`](TeamMemberBuilder::is_agent)
    /// - [`is_partner`](TeamMemberBuilder::is_partner)
    /// - [`role`](TeamMemberBuilder::role)
    /// - [`status`](TeamMemberBuilder::status)
    /// - [`updated_at`](TeamMemberBuilder::updated_at)
    pub fn build(self) -> Result<TeamMember, BuildError> {
        Ok(TeamMember {
            account: self
                .account
                .ok_or_else(|| BuildError::missing_field("account"))?,
            authorized_role: self.authorized_role,
            created_at: self
                .created_at
                .ok_or_else(|| BuildError::missing_field("created_at"))?,
            email: self.email,
            id: self.id.ok_or_else(|| BuildError::missing_field("id"))?,
            is_agent: self
                .is_agent
                .ok_or_else(|| BuildError::missing_field("is_agent"))?,
            is_partner: self
                .is_partner
                .ok_or_else(|| BuildError::missing_field("is_partner"))?,
            legal_name: self.legal_name,
            partner_org_payout_percentage: self.partner_org_payout_percentage,
            reports: self.reports,
            reports_to_chain: self.reports_to_chain,
            reports_to_id: self.reports_to_id,
            role: self.role.ok_or_else(|| BuildError::missing_field("role"))?,
            status: self
                .status
                .ok_or_else(|| BuildError::missing_field("status"))?,
            team_name: self.team_name,
            updated_at: self
                .updated_at
                .ok_or_else(|| BuildError::missing_field("updated_at"))?,
            user: self.user,
        })
    }
}
