pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct UpdateOidcTrustsRequest {
    /// Roles an exchanged token may assume, prefixed `aurl_`. You need permission to grant every role you link.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub assumable_role_ids: Option<Vec<String>>,
    /// The `aud` an exchanged token must carry, matched exactly.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub audience: Option<String>,
    /// Other claims the token must carry. Every condition must match. Each claim can appear once.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub claim_conditions: Option<Vec<UpdateOidcTrustsRequestClaimConditionsItem>>,
    /// IPv4/IPv6 CIDR ranges a token exchange must come from, for example `["203.0.113.0/24"]`. Empty or `null` accepts any IP.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ip_allowlist: Option<Vec<String>>,
    /// The identity provider's OIDC issuer URL, for example `https://token.actions.githubusercontent.com`. Exchanged tokens must carry exactly this `iss`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub issuer: Option<String>,
    /// Human-readable name identifying the trust.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    /// Subjects a token may carry. The token's `sub` must match at least one. A wildcard pattern must hold at least one literal character, so `*` alone is refused. Scope it to the workload you mean to trust.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub subject_patterns: Option<Vec<UpdateOidcTrustsRequestSubjectPatternsItem>>,
}

impl UpdateOidcTrustsRequest {
    pub fn builder() -> UpdateOidcTrustsRequestBuilder {
        <UpdateOidcTrustsRequestBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct UpdateOidcTrustsRequestBuilder {
    assumable_role_ids: Option<Vec<String>>,
    audience: Option<String>,
    claim_conditions: Option<Vec<UpdateOidcTrustsRequestClaimConditionsItem>>,
    ip_allowlist: Option<Vec<String>>,
    issuer: Option<String>,
    name: Option<String>,
    subject_patterns: Option<Vec<UpdateOidcTrustsRequestSubjectPatternsItem>>,
}

impl UpdateOidcTrustsRequestBuilder {
    pub fn assumable_role_ids(mut self, value: Vec<String>) -> Self {
        self.assumable_role_ids = Some(value);
        self
    }

    pub fn audience(mut self, value: impl Into<String>) -> Self {
        self.audience = Some(value.into());
        self
    }

    pub fn claim_conditions(
        mut self,
        value: Vec<UpdateOidcTrustsRequestClaimConditionsItem>,
    ) -> Self {
        self.claim_conditions = Some(value);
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

    pub fn subject_patterns(
        mut self,
        value: Vec<UpdateOidcTrustsRequestSubjectPatternsItem>,
    ) -> Self {
        self.subject_patterns = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`UpdateOidcTrustsRequest`].
    pub fn build(self) -> Result<UpdateOidcTrustsRequest, BuildError> {
        Ok(UpdateOidcTrustsRequest {
            assumable_role_ids: self.assumable_role_ids,
            audience: self.audience,
            claim_conditions: self.claim_conditions,
            ip_allowlist: self.ip_allowlist,
            issuer: self.issuer,
            name: self.name,
            subject_patterns: self.subject_patterns,
        })
    }
}
