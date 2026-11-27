pub use crate::prelude::*;

/// The billing address.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct CreateDirectRequestBillingDetailsAddress2 {
    /// City.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub city: Option<String>,
    /// Two-letter ISO 3166-1 country code.
    #[serde(default)]
    pub country: String,
    /// Street address, first line.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub line1: Option<String>,
    /// Street address, second line.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub line2: Option<String>,
    /// Postal code.
    #[serde(default)]
    pub postal_code: String,
    /// State, province or region.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub state: Option<String>,
}

impl CreateDirectRequestBillingDetailsAddress2 {
    pub fn builder() -> CreateDirectRequestBillingDetailsAddress2Builder {
        <CreateDirectRequestBillingDetailsAddress2Builder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct CreateDirectRequestBillingDetailsAddress2Builder {
    city: Option<String>,
    country: Option<String>,
    line1: Option<String>,
    line2: Option<String>,
    postal_code: Option<String>,
    state: Option<String>,
}

impl CreateDirectRequestBillingDetailsAddress2Builder {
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

    pub fn postal_code(mut self, value: impl Into<String>) -> Self {
        self.postal_code = Some(value.into());
        self
    }

    pub fn state(mut self, value: impl Into<String>) -> Self {
        self.state = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`CreateDirectRequestBillingDetailsAddress2`].
    /// This method will fail if any of the following fields are not set:
    /// - [`country`](CreateDirectRequestBillingDetailsAddress2Builder::country)
    /// - [`postal_code`](CreateDirectRequestBillingDetailsAddress2Builder::postal_code)
    pub fn build(self) -> Result<CreateDirectRequestBillingDetailsAddress2, BuildError> {
        Ok(CreateDirectRequestBillingDetailsAddress2 {
            city: self.city,
            country: self
                .country
                .ok_or_else(|| BuildError::missing_field("country"))?,
            line1: self.line1,
            line2: self.line2,
            postal_code: self
                .postal_code
                .ok_or_else(|| BuildError::missing_field("postal_code"))?,
            state: self.state,
        })
    }
}
