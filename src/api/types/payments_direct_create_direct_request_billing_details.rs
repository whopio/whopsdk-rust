pub use crate::prelude::*;

/// The buyer's billing details.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct CreateDirectRequestBillingDetails {
    /// The billing address.
    #[serde(default)]
    pub address: CreateDirectRequestBillingDetailsAddress,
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

impl CreateDirectRequestBillingDetails {
    pub fn builder() -> CreateDirectRequestBillingDetailsBuilder {
        <CreateDirectRequestBillingDetailsBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct CreateDirectRequestBillingDetailsBuilder {
    address: Option<CreateDirectRequestBillingDetailsAddress>,
    email: Option<String>,
    name: Option<String>,
    phone: Option<String>,
}

impl CreateDirectRequestBillingDetailsBuilder {
    pub fn address(mut self, value: CreateDirectRequestBillingDetailsAddress) -> Self {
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

    /// Consumes the builder and constructs a [`CreateDirectRequestBillingDetails`].
    /// This method will fail if any of the following fields are not set:
    /// - [`address`](CreateDirectRequestBillingDetailsBuilder::address)
    /// - [`email`](CreateDirectRequestBillingDetailsBuilder::email)
    /// - [`name`](CreateDirectRequestBillingDetailsBuilder::name)
    pub fn build(self) -> Result<CreateDirectRequestBillingDetails, BuildError> {
        Ok(CreateDirectRequestBillingDetails {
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
