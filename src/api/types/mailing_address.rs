pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct MailingAddress {
    /// The city. `null` when none was entered.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub city: Option<String>,
    /// The ISO 3166-1 alpha-2 country code, such as `US`. `null` when none was entered.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub country: Option<String>,
    /// When the address was first saved, as an ISO 8601 timestamp.
    #[serde(default)]
    pub created_at: String,
    /// Mailing address ID, prefixed `ma_`.
    #[serde(default)]
    pub id: String,
    /// The first street address line. `null` when none was entered.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub line1: Option<String>,
    /// The second street address line, such as an apartment or suite. `null` when none was entered.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub line2: Option<String>,
    /// The name entered with the address. `null` when none was entered.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    /// The phone number last saved with this address. `null` when none was saved, or for a member's address without `member:phone:read` on the account.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub phone: Option<String>,
    /// The postal or ZIP code. `null` when none was entered.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub postal_code: Option<String>,
    /// The state, province or region, such as `CA`. `null` when none was entered.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub state: Option<String>,
    /// When the address was last changed, as an ISO 8601 timestamp.
    #[serde(default)]
    pub updated_at: String,
}

impl MailingAddress {
    pub fn builder() -> MailingAddressBuilder {
        <MailingAddressBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct MailingAddressBuilder {
    city: Option<String>,
    country: Option<String>,
    created_at: Option<String>,
    id: Option<String>,
    line1: Option<String>,
    line2: Option<String>,
    name: Option<String>,
    phone: Option<String>,
    postal_code: Option<String>,
    state: Option<String>,
    updated_at: Option<String>,
}

impl MailingAddressBuilder {
    pub fn city(mut self, value: impl Into<String>) -> Self {
        self.city = Some(value.into());
        self
    }

    pub fn country(mut self, value: impl Into<String>) -> Self {
        self.country = Some(value.into());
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

    pub fn line1(mut self, value: impl Into<String>) -> Self {
        self.line1 = Some(value.into());
        self
    }

    pub fn line2(mut self, value: impl Into<String>) -> Self {
        self.line2 = Some(value.into());
        self
    }

    pub fn name(mut self, value: impl Into<String>) -> Self {
        self.name = Some(value.into());
        self
    }

    pub fn phone(mut self, value: impl Into<String>) -> Self {
        self.phone = Some(value.into());
        self
    }

    pub fn postal_code(mut self, value: impl Into<String>) -> Self {
        self.postal_code = Some(value.into());
        self
    }

    pub fn state(mut self, value: impl Into<String>) -> Self {
        self.state = Some(value.into());
        self
    }

    pub fn updated_at(mut self, value: impl Into<String>) -> Self {
        self.updated_at = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`MailingAddress`].
    /// This method will fail if any of the following fields are not set:
    /// - [`created_at`](MailingAddressBuilder::created_at)
    /// - [`id`](MailingAddressBuilder::id)
    /// - [`updated_at`](MailingAddressBuilder::updated_at)
    pub fn build(self) -> Result<MailingAddress, BuildError> {
        Ok(MailingAddress {
            city: self.city,
            country: self.country,
            created_at: self
                .created_at
                .ok_or_else(|| BuildError::missing_field("created_at"))?,
            id: self.id.ok_or_else(|| BuildError::missing_field("id"))?,
            line1: self.line1,
            line2: self.line2,
            name: self.name,
            phone: self.phone,
            postal_code: self.postal_code,
            state: self.state,
            updated_at: self
                .updated_at
                .ok_or_else(|| BuildError::missing_field("updated_at"))?,
        })
    }
}
