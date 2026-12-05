pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct CreateImportsRequest {
    /// The account to import into, prefixed `biz_`.
    #[serde(default)]
    pub account_id: String,
    /// The uploaded export files: the IDs of files uploaded through the files API. Required for file sources (`jobber`, `housecall_pro`, `servicetitan`, `csv_customers`).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub file_ids: Option<Vec<String>>,
    /// Whether imported products are visible on the storefront.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub products_visible: Option<bool>,
    /// Where to import from. File sources (`jobber`, `housecall_pro`, `servicetitan`, `csv_customers`) take `file_ids`, store sources like `shopify` take `url`, and `stripe` takes neither.
    pub source: CreateImportsRequestSource,
    /// Which data types to preview. Defaults to all the source has.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub types: Option<Vec<CreateImportsRequestTypesItem>>,
    /// The store or creator page address. Required for store sources (every source except the file sources and `stripe`).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub url: Option<String>,
}

impl CreateImportsRequest {
    pub fn builder() -> CreateImportsRequestBuilder {
        <CreateImportsRequestBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct CreateImportsRequestBuilder {
    account_id: Option<String>,
    file_ids: Option<Vec<String>>,
    products_visible: Option<bool>,
    source: Option<CreateImportsRequestSource>,
    types: Option<Vec<CreateImportsRequestTypesItem>>,
    url: Option<String>,
}

impl CreateImportsRequestBuilder {
    pub fn account_id(mut self, value: impl Into<String>) -> Self {
        self.account_id = Some(value.into());
        self
    }

    pub fn file_ids(mut self, value: Vec<String>) -> Self {
        self.file_ids = Some(value);
        self
    }

    pub fn products_visible(mut self, value: bool) -> Self {
        self.products_visible = Some(value);
        self
    }

    pub fn source(mut self, value: CreateImportsRequestSource) -> Self {
        self.source = Some(value);
        self
    }

    pub fn types(mut self, value: Vec<CreateImportsRequestTypesItem>) -> Self {
        self.types = Some(value);
        self
    }

    pub fn url(mut self, value: impl Into<String>) -> Self {
        self.url = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`CreateImportsRequest`].
    /// This method will fail if any of the following fields are not set:
    /// - [`account_id`](CreateImportsRequestBuilder::account_id)
    /// - [`source`](CreateImportsRequestBuilder::source)
    pub fn build(self) -> Result<CreateImportsRequest, BuildError> {
        Ok(CreateImportsRequest {
            account_id: self
                .account_id
                .ok_or_else(|| BuildError::missing_field("account_id"))?,
            file_ids: self.file_ids,
            products_visible: self.products_visible,
            source: self
                .source
                .ok_or_else(|| BuildError::missing_field("source"))?,
            types: self.types,
            url: self.url,
        })
    }
}
