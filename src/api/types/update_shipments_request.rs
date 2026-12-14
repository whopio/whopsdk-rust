pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct UpdateShipmentsRequest {
    /// Pass exactly one of `tracking_number` or `rate_id`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub label: Option<UpdateShipmentsRequestLabel>,
    /// The lines this box carries, replaced as a whole. Each line must be on a paid payment of the shipment's order.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub line_items: Option<Vec<UpdateShipmentsRequestLineItemsItem>>,
}

impl UpdateShipmentsRequest {
    pub fn builder() -> UpdateShipmentsRequestBuilder {
        <UpdateShipmentsRequestBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct UpdateShipmentsRequestBuilder {
    label: Option<UpdateShipmentsRequestLabel>,
    line_items: Option<Vec<UpdateShipmentsRequestLineItemsItem>>,
}

impl UpdateShipmentsRequestBuilder {
    pub fn label(mut self, value: UpdateShipmentsRequestLabel) -> Self {
        self.label = Some(value);
        self
    }

    pub fn line_items(mut self, value: Vec<UpdateShipmentsRequestLineItemsItem>) -> Self {
        self.line_items = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`UpdateShipmentsRequest`].
    pub fn build(self) -> Result<UpdateShipmentsRequest, BuildError> {
        Ok(UpdateShipmentsRequest {
            label: self.label,
            line_items: self.line_items,
        })
    }
}
