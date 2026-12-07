pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct ShipmentLineItem {
    /// Shipment line item ID, prefixed `li_`.
    #[serde(default)]
    pub id: String,
    /// The item's name as shown at checkout.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub label: Option<String>,
    /// The product the variant belongs to, prefixed `prod_`. Null for a variant with no product.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub product_id: Option<String>,
    /// The product's current title, or `null` when the item has no product.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub product_title: Option<String>,
    /// How many units of the line this parcel carries.
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers")]
    pub quantity: f64,
    /// The variant this parcel carries, prefixed `plan_`. It names the line of the shipment's payment that this parcel fulfills. Null when the variant has since been deleted.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub variant_id: Option<String>,
    /// The variant's current title, or `null` when the variant has been deleted or has no title.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub variant_title: Option<String>,
}

impl ShipmentLineItem {
    pub fn builder() -> ShipmentLineItemBuilder {
        <ShipmentLineItemBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct ShipmentLineItemBuilder {
    id: Option<String>,
    label: Option<String>,
    product_id: Option<String>,
    product_title: Option<String>,
    quantity: Option<f64>,
    variant_id: Option<String>,
    variant_title: Option<String>,
}

impl ShipmentLineItemBuilder {
    pub fn id(mut self, value: impl Into<String>) -> Self {
        self.id = Some(value.into());
        self
    }

    pub fn label(mut self, value: impl Into<String>) -> Self {
        self.label = Some(value.into());
        self
    }

    pub fn product_id(mut self, value: impl Into<String>) -> Self {
        self.product_id = Some(value.into());
        self
    }

    pub fn product_title(mut self, value: impl Into<String>) -> Self {
        self.product_title = Some(value.into());
        self
    }

    pub fn quantity(mut self, value: f64) -> Self {
        self.quantity = Some(value);
        self
    }

    pub fn variant_id(mut self, value: impl Into<String>) -> Self {
        self.variant_id = Some(value.into());
        self
    }

    pub fn variant_title(mut self, value: impl Into<String>) -> Self {
        self.variant_title = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`ShipmentLineItem`].
    /// This method will fail if any of the following fields are not set:
    /// - [`id`](ShipmentLineItemBuilder::id)
    /// - [`quantity`](ShipmentLineItemBuilder::quantity)
    pub fn build(self) -> Result<ShipmentLineItem, BuildError> {
        Ok(ShipmentLineItem {
            id: self.id.ok_or_else(|| BuildError::missing_field("id"))?,
            label: self.label,
            product_id: self.product_id,
            product_title: self.product_title,
            quantity: self
                .quantity
                .ok_or_else(|| BuildError::missing_field("quantity"))?,
            variant_id: self.variant_id,
            variant_title: self.variant_title,
        })
    }
}
