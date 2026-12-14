pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct CreateShipmentsRequest {
    /// The unique identifier of the account, prefixed `biz_`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub account_id: Option<String>,
    /// Pass exactly one of `tracking_number` or `rate_id`.
    #[serde(default)]
    pub label: CreateShipmentsRequestLabel,
    /// The payment lines this box carries. The payments come from these lines.
    #[serde(default)]
    pub line_items: Vec<CreateShipmentsRequestLineItemsItem>,
}

impl CreateShipmentsRequest {
    pub fn builder() -> CreateShipmentsRequestBuilder {
        <CreateShipmentsRequestBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct CreateShipmentsRequestBuilder {
    account_id: Option<String>,
    label: Option<CreateShipmentsRequestLabel>,
    line_items: Option<Vec<CreateShipmentsRequestLineItemsItem>>,
}

impl CreateShipmentsRequestBuilder {
    pub fn account_id(mut self, value: impl Into<String>) -> Self {
        self.account_id = Some(value.into());
        self
    }

    pub fn label(mut self, value: CreateShipmentsRequestLabel) -> Self {
        self.label = Some(value);
        self
    }

    pub fn line_items(mut self, value: Vec<CreateShipmentsRequestLineItemsItem>) -> Self {
        self.line_items = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`CreateShipmentsRequest`].
    /// This method will fail if any of the following fields are not set:
    /// - [`label`](CreateShipmentsRequestBuilder::label)
    /// - [`line_items`](CreateShipmentsRequestBuilder::line_items)
    pub fn build(self) -> Result<CreateShipmentsRequest, BuildError> {
        Ok(CreateShipmentsRequest {
            account_id: self.account_id,
            label: self
                .label
                .ok_or_else(|| BuildError::missing_field("label"))?,
            line_items: self
                .line_items
                .ok_or_else(|| BuildError::missing_field("line_items"))?,
        })
    }
}
