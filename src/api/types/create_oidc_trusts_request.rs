pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct CreateOidcTrustsRequest {
    /// The account that owns the trust, prefixed `biz_`.
    #[serde(default)]
    pub account_id: String,
    /// Roles an exchanged token may assume, prefixed `aurl_`. You need permission to grant every role you link.
    #[serde(default)]
    pub assumable_role_ids: Vec<String>,
    /// The `aud` an exchanged token must carry, matched exactly.
    #[serde(default)]
    pub audience: String,
    /// Other claims the token must carry. Every condition must match. Each claim can appear once.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub claim_conditions: Option<Vec<CreateOidcTrustsRequestClaimConditionsItem>>,
    /// IPv4/IPv6 CIDR ranges a token exchange must come from, for example `["203.0.113.0/24"]`. Empty or `null` accepts any IP.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ip_allowlist: Option<Vec<String>>,
    /// The identity provider's OIDC issuer URL, for example `https://token.actions.githubusercontent.com`. Exchanged tokens must carry exactly this `iss`.
    #[serde(default)]
    pub issuer: String,
    /// Human-readable name identifying the trust.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    /// Subjects a token may carry. The token's `sub` must match at least one. A wildcard pattern must hold at least one literal character, so `*` alone is refused. Scope it to the workload you mean to trust.
    #[serde(default)]
    pub subject_patterns: Vec<CreateOidcTrustsRequestSubjectPatternsItem>,
}

impl CreateOidcTrustsRequest {
    pub fn builder() -> CreateOidcTrustsRequestBuilder {
        <CreateOidcTrustsRequestBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct CreateOidcTrustsRequestBuilder {
    account_id: Option<String>,
    assumable_role_ids: Option<Vec<String>>,
    audience: Option<String>,
    claim_conditions: Option<Vec<CreateOidcTrustsRequestClaimConditionsItem>>,
    ip_allowlist: Option<Vec<String>>,
    issuer: Option<String>,
    name: Option<String>,
    subject_patterns: Option<Vec<CreateOidcTrustsRequestSubjectPatternsItem>>,
}

impl CreateOidcTrustsRequestBuilder {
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

    pub fn claim_conditions(
        mut self,
        value: Vec<CreateOidcTrustsRequestClaimConditionsItem>,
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
        value: Vec<CreateOidcTrustsRequestSubjectPatternsItem>,
    ) -> Self {
        self.subject_patterns = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`CreateOidcTrustsRequest`].
    /// This method will fail if any of the following fields are not set:
    /// - [`account_id`](CreateOidcTrustsRequestBuilder::account_id)
    /// - [`assumable_role_ids`](CreateOidcTrustsRequestBuilder::assumable_role_ids)
    /// - [`audience`](CreateOidcTrustsRequestBuilder::audience)
    /// - [`issuer`](CreateOidcTrustsRequestBuilder::issuer)
    /// - [`subject_patterns`](CreateOidcTrustsRequestBuilder::subject_patterns)
    pub fn build(self) -> Result<CreateOidcTrustsRequest, BuildError> {
        Ok(CreateOidcTrustsRequest {
            account_id: self
                .account_id
                .ok_or_else(|| BuildError::missing_field("account_id"))?,
            assumable_role_ids: self
                .assumable_role_ids
                .ok_or_else(|| BuildError::missing_field("assumable_role_ids"))?,
            audience: self
                .audience
                .ok_or_else(|| BuildError::missing_field("audience"))?,
            claim_conditions: self.claim_conditions,
            ip_allowlist: self.ip_allowlist,
            issuer: self
                .issuer
                .ok_or_else(|| BuildError::missing_field("issuer"))?,
            name: self.name,
            subject_patterns: self
                .subject_patterns
                .ok_or_else(|| BuildError::missing_field("subject_patterns"))?,
        })
    }
}
