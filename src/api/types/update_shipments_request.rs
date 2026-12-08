pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct UpdateShipmentsRequest {
    /// The lines this box carries, replaced as a whole. Each line must be on a paid payment of the shipment's order.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub line_items: Option<Vec<UpdateShipmentsRequestLineItemsItem>>,
    /// The new carrier-assigned tracking number.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tracking_number: Option<String>,
}

impl UpdateShipmentsRequest {
    pub fn builder() -> UpdateShipmentsRequestBuilder {
        <UpdateShipmentsRequestBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct UpdateShipmentsRequestBuilder {
    line_items: Option<Vec<UpdateShipmentsRequestLineItemsItem>>,
    tracking_number: Option<String>,
}

impl UpdateShipmentsRequestBuilder {
    pub fn line_items(mut self, value: Vec<UpdateShipmentsRequestLineItemsItem>) -> Self {
        self.line_items = Some(value);
        self
    }

    pub fn tracking_number(mut self, value: impl Into<String>) -> Self {
        self.tracking_number = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`UpdateShipmentsRequest`].
    pub fn build(self) -> Result<UpdateShipmentsRequest, BuildError> {
        Ok(UpdateShipmentsRequest {
            line_items: self.line_items,
            tracking_number: self.tracking_number,
        })
    }
}
