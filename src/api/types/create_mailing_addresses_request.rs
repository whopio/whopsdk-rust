pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct CreateMailingAddressesRequest {
    /// City name.
    #[serde(default)]
    pub city: String,
    /// ISO 3166-1 alpha-2 country code, such as `US`.
    #[serde(default)]
    pub country: String,
    /// First line of the street address.
    #[serde(default)]
    pub line1: String,
    /// Second line of the street address, such as an apartment or suite.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub line2: Option<String>,
    /// The member the address is for, prefixed `mber_`.
    #[serde(default)]
    pub member_id: String,
    /// The recipient's full name.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    /// Postal or ZIP code. Required in countries that use one.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub postal_code: Option<String>,
    /// State, province, or region code, such as `CA`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub state: Option<String>,
}

impl CreateMailingAddressesRequest {
    pub fn builder() -> CreateMailingAddressesRequestBuilder {
        <CreateMailingAddressesRequestBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct CreateMailingAddressesRequestBuilder {
    city: Option<String>,
    country: Option<String>,
    line1: Option<String>,
    line2: Option<String>,
    member_id: Option<String>,
    name: Option<String>,
    postal_code: Option<String>,
    state: Option<String>,
}

impl CreateMailingAddressesRequestBuilder {
    pub fn city(mut self, value: impl Into<String>) -> Self {
        self.city = Some(value.into());
        self
    }

    pub fn country(mut self, value: impl Into<String>) -> Self {
        self.country = Some(value.into());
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

    pub fn member_id(mut self, value: impl Into<String>) -> Self {
        self.member_id = Some(value.into());
        self
    }

    pub fn name(mut self, value: impl Into<String>) -> Self {
        self.name = Some(value.into());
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

    /// Consumes the builder and constructs a [`CreateMailingAddressesRequest`].
    /// This method will fail if any of the following fields are not set:
    /// - [`city`](CreateMailingAddressesRequestBuilder::city)
    /// - [`country`](CreateMailingAddressesRequestBuilder::country)
    /// - [`line1`](CreateMailingAddressesRequestBuilder::line1)
    /// - [`member_id`](CreateMailingAddressesRequestBuilder::member_id)
    pub fn build(self) -> Result<CreateMailingAddressesRequest, BuildError> {
        Ok(CreateMailingAddressesRequest {
            city: self.city.ok_or_else(|| BuildError::missing_field("city"))?,
            country: self
                .country
                .ok_or_else(|| BuildError::missing_field("country"))?,
            line1: self
                .line1
                .ok_or_else(|| BuildError::missing_field("line1"))?,
            line2: self.line2,
            member_id: self
                .member_id
                .ok_or_else(|| BuildError::missing_field("member_id"))?,
            name: self.name,
            postal_code: self.postal_code,
            state: self.state,
        })
    }
}
