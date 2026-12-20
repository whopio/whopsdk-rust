pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct AccountTaxRegistration {
    /// Code of the country that issued the registration, in ISO 3166-1 alpha-2 format. `XI` for a Northern Ireland registration. `null` for an EU OSS registration, or an EU VAT number without a recognized country prefix.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub country: Option<String>,
    /// Tax identifier ID, prefixed `txid_`.
    #[serde(default)]
    pub id: String,
    /// Last four letters or digits of the registration number.
    #[serde(default)]
    pub last4: String,
    /// Tax ID type.
    pub r#type: AccountTaxRegistrationType,
    pub validation: AccountTaxValidation,
    /// Full registration number for public registration types only, for example `DE123456789`. See the [tax IDs guide](/developer/guides/tax-ids). `null` for other types, which show only `last4`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub value: Option<String>,
}

impl AccountTaxRegistration {
    pub fn builder() -> AccountTaxRegistrationBuilder {
        <AccountTaxRegistrationBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct AccountTaxRegistrationBuilder {
    country: Option<String>,
    id: Option<String>,
    last4: Option<String>,
    r#type: Option<AccountTaxRegistrationType>,
    validation: Option<AccountTaxValidation>,
    value: Option<String>,
}

impl AccountTaxRegistrationBuilder {
    pub fn country(mut self, value: impl Into<String>) -> Self {
        self.country = Some(value.into());
        self
    }

    pub fn id(mut self, value: impl Into<String>) -> Self {
        self.id = Some(value.into());
        self
    }

    pub fn last4(mut self, value: impl Into<String>) -> Self {
        self.last4 = Some(value.into());
        self
    }

    pub fn r#type(mut self, value: AccountTaxRegistrationType) -> Self {
        self.r#type = Some(value);
        self
    }

    pub fn validation(mut self, value: AccountTaxValidation) -> Self {
        self.validation = Some(value);
        self
    }

    pub fn value(mut self, value: impl Into<String>) -> Self {
        self.value = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`AccountTaxRegistration`].
    /// This method will fail if any of the following fields are not set:
    /// - [`id`](AccountTaxRegistrationBuilder::id)
    /// - [`last4`](AccountTaxRegistrationBuilder::last4)
    /// - [`r#type`](AccountTaxRegistrationBuilder::r#type)
    /// - [`validation`](AccountTaxRegistrationBuilder::validation)
    pub fn build(self) -> Result<AccountTaxRegistration, BuildError> {
        Ok(AccountTaxRegistration {
            country: self.country,
            id: self.id.ok_or_else(|| BuildError::missing_field("id"))?,
            last4: self
                .last4
                .ok_or_else(|| BuildError::missing_field("last4"))?,
            r#type: self
                .r#type
                .ok_or_else(|| BuildError::missing_field("r#type"))?,
            validation: self
                .validation
                .ok_or_else(|| BuildError::missing_field("validation"))?,
            value: self.value,
        })
    }
}
