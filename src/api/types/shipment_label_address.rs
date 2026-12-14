pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct ShipmentLabelAddress {
    /// The city.
    #[serde(default)]
    pub city: String,
    /// The two-letter country code. Only `US` is supported.
    pub country: ShipmentLabelAddressCountry,
    /// The street address.
    #[serde(default)]
    pub line1: String,
    /// The apartment, suite or unit.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub line2: Option<String>,
    /// The sender's name or business name.
    #[serde(default)]
    pub name: String,
    /// The phone number the carrier can reach.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub phone: Option<String>,
    /// The ZIP code.
    #[serde(default)]
    pub postal_code: String,
    /// The two-letter state code.
    #[serde(default)]
    pub state: String,
}

impl ShipmentLabelAddress {
    pub fn builder() -> ShipmentLabelAddressBuilder {
        <ShipmentLabelAddressBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct ShipmentLabelAddressBuilder {
    city: Option<String>,
    country: Option<ShipmentLabelAddressCountry>,
    line1: Option<String>,
    line2: Option<String>,
    name: Option<String>,
    phone: Option<String>,
    postal_code: Option<String>,
    state: Option<String>,
}

impl ShipmentLabelAddressBuilder {
    pub fn city(mut self, value: impl Into<String>) -> Self {
        self.city = Some(value.into());
        self
    }

    pub fn country(mut self, value: ShipmentLabelAddressCountry) -> Self {
        self.country = Some(value);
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

    /// Consumes the builder and constructs a [`ShipmentLabelAddress`].
    /// This method will fail if any of the following fields are not set:
    /// - [`city`](ShipmentLabelAddressBuilder::city)
    /// - [`country`](ShipmentLabelAddressBuilder::country)
    /// - [`line1`](ShipmentLabelAddressBuilder::line1)
    /// - [`name`](ShipmentLabelAddressBuilder::name)
    /// - [`postal_code`](ShipmentLabelAddressBuilder::postal_code)
    /// - [`state`](ShipmentLabelAddressBuilder::state)
    pub fn build(self) -> Result<ShipmentLabelAddress, BuildError> {
        Ok(ShipmentLabelAddress {
            city: self.city.ok_or_else(|| BuildError::missing_field("city"))?,
            country: self
                .country
                .ok_or_else(|| BuildError::missing_field("country"))?,
            line1: self
                .line1
                .ok_or_else(|| BuildError::missing_field("line1"))?,
            line2: self.line2,
            name: self.name.ok_or_else(|| BuildError::missing_field("name"))?,
            phone: self.phone,
            postal_code: self
                .postal_code
                .ok_or_else(|| BuildError::missing_field("postal_code"))?,
            state: self
                .state
                .ok_or_else(|| BuildError::missing_field("state"))?,
        })
    }
}
