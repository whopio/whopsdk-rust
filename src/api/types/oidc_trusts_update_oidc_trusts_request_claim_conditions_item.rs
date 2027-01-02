pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct UpdateOidcTrustsRequestClaimConditionsItem {
    /// The name of the token claim to check, for example `repository_owner`.
    #[serde(default)]
    pub claim: String,
    /// How each value is compared with the claim. `exact` requires the same string. `wildcard` lets `*` match any run of characters and `?` one character, and `\` escapes the next character.
    pub r#match: UpdateOidcTrustsRequestClaimConditionsItemMatch,
    /// Values the claim may have. The claim matches when it matches any one of them.
    #[serde(default)]
    pub values: Vec<String>,
}

impl UpdateOidcTrustsRequestClaimConditionsItem {
    pub fn builder() -> UpdateOidcTrustsRequestClaimConditionsItemBuilder {
        <UpdateOidcTrustsRequestClaimConditionsItemBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct UpdateOidcTrustsRequestClaimConditionsItemBuilder {
    claim: Option<String>,
    r#match: Option<UpdateOidcTrustsRequestClaimConditionsItemMatch>,
    values: Option<Vec<String>>,
}

impl UpdateOidcTrustsRequestClaimConditionsItemBuilder {
    pub fn claim(mut self, value: impl Into<String>) -> Self {
        self.claim = Some(value.into());
        self
    }

    pub fn r#match(mut self, value: UpdateOidcTrustsRequestClaimConditionsItemMatch) -> Self {
        self.r#match = Some(value);
        self
    }

    pub fn values(mut self, value: Vec<String>) -> Self {
        self.values = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`UpdateOidcTrustsRequestClaimConditionsItem`].
    /// This method will fail if any of the following fields are not set:
    /// - [`claim`](UpdateOidcTrustsRequestClaimConditionsItemBuilder::claim)
    /// - [`r#match`](UpdateOidcTrustsRequestClaimConditionsItemBuilder::r#match)
    /// - [`values`](UpdateOidcTrustsRequestClaimConditionsItemBuilder::values)
    pub fn build(self) -> Result<UpdateOidcTrustsRequestClaimConditionsItem, BuildError> {
        Ok(UpdateOidcTrustsRequestClaimConditionsItem {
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
