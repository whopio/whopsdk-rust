pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct ConfirmImportsRequest {
    /// Whether imported products are visible on the storefront. Defaults to the value set when the import was created.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub products_visible: Option<bool>,
    /// Which of the import's data types to write. Defaults to all of them.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub types: Option<Vec<ConfirmImportsRequestTypesItem>>,
}

impl ConfirmImportsRequest {
    pub fn builder() -> ConfirmImportsRequestBuilder {
        <ConfirmImportsRequestBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct ConfirmImportsRequestBuilder {
    products_visible: Option<bool>,
    types: Option<Vec<ConfirmImportsRequestTypesItem>>,
}

impl ConfirmImportsRequestBuilder {
    pub fn products_visible(mut self, value: bool) -> Self {
        self.products_visible = Some(value);
        self
    }

    pub fn types(mut self, value: Vec<ConfirmImportsRequestTypesItem>) -> Self {
        self.types = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`ConfirmImportsRequest`].
    pub fn build(self) -> Result<ConfirmImportsRequest, BuildError> {
        Ok(ConfirmImportsRequest {
            products_visible: self.products_visible,
            types: self.types,
        })
    }
}
