pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct CreateQuoteShipmentsRequestShipFrom {
    #[serde(default)]
    pub city: String,
    pub country: CreateQuoteShipmentsRequestShipFromCountry,
    #[serde(default)]
    pub line1: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub line2: Option<String>,
    #[serde(default)]
    pub name: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub phone: Option<String>,
    #[serde(default)]
    pub postal_code: String,
    #[serde(default)]
    pub state: String,
}

impl CreateQuoteShipmentsRequestShipFrom {
    pub fn builder() -> CreateQuoteShipmentsRequestShipFromBuilder {
        <CreateQuoteShipmentsRequestShipFromBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct CreateQuoteShipmentsRequestShipFromBuilder {
    city: Option<String>,
    country: Option<CreateQuoteShipmentsRequestShipFromCountry>,
    line1: Option<String>,
    line2: Option<String>,
    name: Option<String>,
    phone: Option<String>,
    postal_code: Option<String>,
    state: Option<String>,
}

impl CreateQuoteShipmentsRequestShipFromBuilder {
    pub fn city(mut self, value: impl Into<String>) -> Self {
        self.city = Some(value.into());
        self
    }

    pub fn country(mut self, value: CreateQuoteShipmentsRequestShipFromCountry) -> Self {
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

    /// Consumes the builder and constructs a [`CreateQuoteShipmentsRequestShipFrom`].
    /// This method will fail if any of the following fields are not set:
    /// - [`city`](CreateQuoteShipmentsRequestShipFromBuilder::city)
    /// - [`country`](CreateQuoteShipmentsRequestShipFromBuilder::country)
    /// - [`line1`](CreateQuoteShipmentsRequestShipFromBuilder::line1)
    /// - [`name`](CreateQuoteShipmentsRequestShipFromBuilder::name)
    /// - [`postal_code`](CreateQuoteShipmentsRequestShipFromBuilder::postal_code)
    /// - [`state`](CreateQuoteShipmentsRequestShipFromBuilder::state)
    pub fn build(self) -> Result<CreateQuoteShipmentsRequestShipFrom, BuildError> {
        Ok(CreateQuoteShipmentsRequestShipFrom {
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
