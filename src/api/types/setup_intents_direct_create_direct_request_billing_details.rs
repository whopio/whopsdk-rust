pub use crate::prelude::*;

/// The buyer's billing details.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct CreateDirectRequestBillingDetails2 {
    /// The billing address.
    #[serde(default)]
    pub address: CreateDirectRequestBillingDetailsAddress2,
    /// The buyer's email. Resolves or creates the user the operation is for.
    #[serde(default)]
    pub email: String,
    /// The name on the card.
    #[serde(default)]
    pub name: String,
    /// The buyer's phone number in E.164 format.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub phone: Option<String>,
}

impl CreateDirectRequestBillingDetails2 {
    pub fn builder() -> CreateDirectRequestBillingDetails2Builder {
        <CreateDirectRequestBillingDetails2Builder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct CreateDirectRequestBillingDetails2Builder {
    address: Option<CreateDirectRequestBillingDetailsAddress2>,
    email: Option<String>,
    name: Option<String>,
    phone: Option<String>,
}

impl CreateDirectRequestBillingDetails2Builder {
    pub fn address(mut self, value: CreateDirectRequestBillingDetailsAddress2) -> Self {
        self.address = Some(value);
        self
    }

    pub fn email(mut self, value: impl Into<String>) -> Self {
        self.email = Some(value.into());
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

    /// Consumes the builder and constructs a [`CreateDirectRequestBillingDetails2`].
    /// This method will fail if any of the following fields are not set:
    /// - [`address`](CreateDirectRequestBillingDetails2Builder::address)
    /// - [`email`](CreateDirectRequestBillingDetails2Builder::email)
    /// - [`name`](CreateDirectRequestBillingDetails2Builder::name)
    pub fn build(self) -> Result<CreateDirectRequestBillingDetails2, BuildError> {
        Ok(CreateDirectRequestBillingDetails2 {
            address: self
                .address
                .ok_or_else(|| BuildError::missing_field("address"))?,
            email: self
                .email
                .ok_or_else(|| BuildError::missing_field("email"))?,
            name: self.name.ok_or_else(|| BuildError::missing_field("name"))?,
            phone: self.phone,
        })
    }
}
