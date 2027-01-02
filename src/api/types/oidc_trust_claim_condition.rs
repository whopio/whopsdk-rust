pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct OidcTrustClaimCondition {
    /// The name of the token claim to check, for example `repository_owner`.
    #[serde(default)]
    pub claim: String,
    /// How each value is compared with the claim. `exact` requires the same string. `wildcard` lets `*` match any run of characters and `?` one character, and `\` escapes the next character.
    pub r#match: OidcTrustClaimConditionMatch,
    #[serde(default)]
    pub values: Vec<String>,
}

impl OidcTrustClaimCondition {
    pub fn builder() -> OidcTrustClaimConditionBuilder {
        <OidcTrustClaimConditionBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct OidcTrustClaimConditionBuilder {
    claim: Option<String>,
    r#match: Option<OidcTrustClaimConditionMatch>,
    values: Option<Vec<String>>,
}

impl OidcTrustClaimConditionBuilder {
    pub fn claim(mut self, value: impl Into<String>) -> Self {
        self.claim = Some(value.into());
        self
    }

    pub fn r#match(mut self, value: OidcTrustClaimConditionMatch) -> Self {
        self.r#match = Some(value);
        self
    }

    pub fn values(mut self, value: Vec<String>) -> Self {
        self.values = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`OidcTrustClaimCondition`].
    /// This method will fail if any of the following fields are not set:
    /// - [`claim`](OidcTrustClaimConditionBuilder::claim)
    /// - [`r#match`](OidcTrustClaimConditionBuilder::r#match)
    /// - [`values`](OidcTrustClaimConditionBuilder::values)
    pub fn build(self) -> Result<OidcTrustClaimCondition, BuildError> {
        Ok(OidcTrustClaimCondition {
            claim: self
                .claim
                .ok_or_else(|| BuildError::missing_field("claim"))?,
            r#match: self
                .r#match
                .ok_or_else(|| BuildError::missing_field("r#match"))?,
            values: self
                .values
                .ok_or_else(|| BuildError::missing_field("values"))?,
        })
    }
}
