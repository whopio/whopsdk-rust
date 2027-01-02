pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct CreateOidcTrustsRequestSubjectPatternsItem {
    /// How `value` is compared with the token's `sub`. `exact` requires the same string. `wildcard` lets `*` match any run of characters and `?` one character, and `\` escapes the next character.
    pub r#match: CreateOidcTrustsRequestSubjectPatternsItemMatch,
    /// The subject to accept, for example `repo:shinetime/deploy:ref:refs/heads/main`.
    #[serde(default)]
    pub value: String,
}

impl CreateOidcTrustsRequestSubjectPatternsItem {
    pub fn builder() -> CreateOidcTrustsRequestSubjectPatternsItemBuilder {
        <CreateOidcTrustsRequestSubjectPatternsItemBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct CreateOidcTrustsRequestSubjectPatternsItemBuilder {
    r#match: Option<CreateOidcTrustsRequestSubjectPatternsItemMatch>,
    value: Option<String>,
}

impl CreateOidcTrustsRequestSubjectPatternsItemBuilder {
    pub fn r#match(mut self, value: CreateOidcTrustsRequestSubjectPatternsItemMatch) -> Self {
        self.r#match = Some(value);
        self
    }

    pub fn value(mut self, value: impl Into<String>) -> Self {
        self.value = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`CreateOidcTrustsRequestSubjectPatternsItem`].
    /// This method will fail if any of the following fields are not set:
    /// - [`r#match`](CreateOidcTrustsRequestSubjectPatternsItemBuilder::r#match)
    /// - [`value`](CreateOidcTrustsRequestSubjectPatternsItemBuilder::value)
    pub fn build(self) -> Result<CreateOidcTrustsRequestSubjectPatternsItem, BuildError> {
        Ok(CreateOidcTrustsRequestSubjectPatternsItem {
            r#match: self
                .r#match
                .ok_or_else(|| BuildError::missing_field("r#match"))?,
            value: self
                .value
                .ok_or_else(|| BuildError::missing_field("value"))?,
        })
    }
}
