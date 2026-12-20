pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct AccountDefaultProductTaxCode {
    /// Product tax code ID, prefixed `ptc_`.
    #[serde(default)]
    pub id: String,
    /// Name of the tax code.
    #[serde(default)]
    pub name: String,
    /// Kind of product the tax code applies to.
    pub product_type: AccountDefaultProductTaxCodeProductType,
}

impl AccountDefaultProductTaxCode {
    pub fn builder() -> AccountDefaultProductTaxCodeBuilder {
        <AccountDefaultProductTaxCodeBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct AccountDefaultProductTaxCodeBuilder {
    id: Option<String>,
    name: Option<String>,
    product_type: Option<AccountDefaultProductTaxCodeProductType>,
}

impl AccountDefaultProductTaxCodeBuilder {
    pub fn id(mut self, value: impl Into<String>) -> Self {
        self.id = Some(value.into());
        self
    }

    pub fn name(mut self, value: impl Into<String>) -> Self {
        self.name = Some(value.into());
        self
    }

    pub fn product_type(mut self, value: AccountDefaultProductTaxCodeProductType) -> Self {
        self.product_type = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`AccountDefaultProductTaxCode`].
    /// This method will fail if any of the following fields are not set:
    /// - [`id`](AccountDefaultProductTaxCodeBuilder::id)
    /// - [`name`](AccountDefaultProductTaxCodeBuilder::name)
    /// - [`product_type`](AccountDefaultProductTaxCodeBuilder::product_type)
    pub fn build(self) -> Result<AccountDefaultProductTaxCode, BuildError> {
        Ok(AccountDefaultProductTaxCode {
            id: self.id.ok_or_else(|| BuildError::missing_field("id"))?,
            name: self.name.ok_or_else(|| BuildError::missing_field("name"))?,
            product_type: self
                .product_type
                .ok_or_else(|| BuildError::missing_field("product_type"))?,
        })
    }
}
