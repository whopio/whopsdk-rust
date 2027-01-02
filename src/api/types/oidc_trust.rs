pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct OidcTrust {
    /// The account that owns the trust, prefixed `biz_`.
    #[serde(default)]
    pub account_id: String,
    #[serde(default)]
    pub assumable_role_ids: Vec<String>,
    /// The `aud` an exchanged token must carry, matched exactly.
    #[serde(default)]
    pub audience: String,
    #[serde(default)]
    pub claim_conditions: Vec<OidcTrustClaimCondition>,
    /// When the trust was created, as an ISO 8601 timestamp.
    #[serde(default)]
    pub created_at: String,
    /// OIDC trust ID, prefixed `oidct_`.
    #[serde(default)]
    pub id: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ip_allowlist: Option<Vec<String>>,
    /// The identity provider's OIDC issuer URL, for example `https://token.actions.githubusercontent.com`. Exchanged tokens must carry exactly this `iss`.
    #[serde(default)]
    pub issuer: String,
    /// Human-readable name identifying the trust. `null` when none was set.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    #[serde(default)]
    pub subject_patterns: Vec<OidcTrustSubjectPattern>,
    /// When the trust was last updated, as an ISO 8601 timestamp.
    #[serde(default)]
    pub updated_at: String,
}

impl OidcTrust {
    pub fn builder() -> OidcTrustBuilder {
        <OidcTrustBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct OidcTrustBuilder {
    account_id: Option<String>,
    assumable_role_ids: Option<Vec<String>>,
    audience: Option<String>,
    claim_conditions: Option<Vec<OidcTrustClaimCondition>>,
    created_at: Option<String>,
    id: Option<String>,
    ip_allowlist: Option<Vec<String>>,
    issuer: Option<String>,
    name: Option<String>,
    subject_patterns: Option<Vec<OidcTrustSubjectPattern>>,
    updated_at: Option<String>,
}

impl OidcTrustBuilder {
    pub fn account_id(mut self, value: impl Into<String>) -> Self {
        self.account_id = Some(value.into());
        self
    }

    pub fn assumable_role_ids(mut self, value: Vec<String>) -> Self {
        self.assumable_role_ids = Some(value);
        self
    }

    pub fn audience(mut self, value: impl Into<String>) -> Self {
        self.audience = Some(value.into());
        self
    }

    pub fn claim_conditions(mut self, value: Vec<OidcTrustClaimCondition>) -> Self {
        self.claim_conditions = Some(value);
        self
    }

    pub fn created_at(mut self, value: impl Into<String>) -> Self {
        self.created_at = Some(value.into());
        self
    }

    pub fn id(mut self, value: impl Into<String>) -> Self {
        self.id = Some(value.into());
        self
    }

    pub fn ip_allowlist(mut self, value: Vec<String>) -> Self {
        self.ip_allowlist = Some(value);
        self
    }

    pub fn issuer(mut self, value: impl Into<String>) -> Self {
        self.issuer = Some(value.into());
        self
    }

    pub fn name(mut self, value: impl Into<String>) -> Self {
        self.name = Some(value.into());
        self
    }

    pub fn subject_patterns(mut self, value: Vec<OidcTrustSubjectPattern>) -> Self {
        self.subject_patterns = Some(value);
        self
    }

    pub fn updated_at(mut self, value: impl Into<String>) -> Self {
        self.updated_at = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`OidcTrust`].
    /// This method will fail if any of the following fields are not set:
    /// - [`account_id`](OidcTrustBuilder::account_id)
    /// - [`assumable_role_ids`](OidcTrustBuilder::assumable_role_ids)
    /// - [`audience`](OidcTrustBuilder::audience)
    /// - [`claim_conditions`](OidcTrustBuilder::claim_conditions)
    /// - [`created_at`](OidcTrustBuilder::created_at)
    /// - [`id`](OidcTrustBuilder::id)
    /// - [`issuer`](OidcTrustBuilder::issuer)
    /// - [`subject_patterns`](OidcTrustBuilder::subject_patterns)
    /// - [`updated_at`](OidcTrustBuilder::updated_at)
    pub fn build(self) -> Result<OidcTrust, BuildError> {
        Ok(OidcTrust {
            account_id: self
                .account_id
                .ok_or_else(|| BuildError::missing_field("account_id"))?,
            assumable_role_ids: self
                .assumable_role_ids
                .ok_or_else(|| BuildError::missing_field("assumable_role_ids"))?,
            audience: self
                .audience
                .ok_or_else(|| BuildError::missing_field("audience"))?,
            claim_conditions: self
                .claim_conditions
                .ok_or_else(|| BuildError::missing_field("claim_conditions"))?,
            created_at: self
                .created_at
                .ok_or_else(|| BuildError::missing_field("created_at"))?,
            id: self.id.ok_or_else(|| BuildError::missing_field("id"))?,
            ip_allowlist: self.ip_allowlist,
            issuer: self
                .issuer
                .ok_or_else(|| BuildError::missing_field("issuer"))?,
            name: self.name,
            subject_patterns: self
                .subject_patterns
                .ok_or_else(|| BuildError::missing_field("subject_patterns"))?,
            updated_at: self
                .updated_at
                .ok_or_else(|| BuildError::missing_field("updated_at"))?,
        })
    }
}
