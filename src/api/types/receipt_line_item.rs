pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct ReceiptLineItem {
    /// The amount taken off this item's `subtotal` by discounts and the promo code, before tax. Returns `null` when no discount was recorded for the item.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub discount_amount: Option<Money>,
    /// Line item ID, prefixed `li_`. `null` on an older payment whose line is read from the payment's variant. A line item whose `id` is `null` can't be shipped.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<String>,
    /// The item's name as shown at checkout (the product title, else the variant title).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub label: Option<String>,
    /// The product the variant belongs to, prefixed `prod_`. When the line item's `id` is `null`, this falls back to the variant's product, so it can be set where the parent's own `product_id` is null. Null for a variant with no product.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub product_id: Option<String>,
    /// The product's current title, or `null` when the item has no product.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub product_title: Option<String>,
    /// How many units were bought.
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers")]
    pub quantity: f64,
    /// How many units of this item were paid back by this payment's pending or succeeded refunds. A refund of an amount, not of items, adds nothing.
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers")]
    pub refunded_quantity: f64,
    /// How many units of this item are left to ship: the units that no shipment carries and no refund paid back. A shipment counts as soon as it has tracking, before the carrier reports on it. This is the default `quantity` when you create a shipment. 0 when the line item's `id` is `null`.
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers")]
    pub shippable_quantity: f64,
    /// How many units of this item have shipped. Only units on shipments that the carrier has reported on count.
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers")]
    pub shipped_quantity: f64,
    /// The variant's stock keeping unit, such as `TSHIRT-LARGE-BLUE`. The seller sets it as free text. An account with billing-reason SKU suffixes gets a suffix that tells why the charge happened. `-S` is a first subscription charge, `-R` is a renewal, and `-C` is a one-time purchase. `-U` means the payment's own metadata has `upsell: true`, and `-F` means nothing was charged. Other billing reasons get the bare SKU. `null` when the variant has no SKU or was deleted.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sku: Option<String>,
    /// The recorded amount for this item's full quantity, before discounts, tax, and fees, in its purchase currency. Returns `null` when no item amount was recorded.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub subtotal: Option<Money>,
    /// The variant bought, prefixed `plan_`. Null when the variant has since been deleted.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub variant_id: Option<String>,
    /// The variant's current title, or `null` when the variant has been deleted or has no title.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub variant_title: Option<String>,
}

impl ReceiptLineItem {
    pub fn builder() -> ReceiptLineItemBuilder {
        <ReceiptLineItemBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct ReceiptLineItemBuilder {
    discount_amount: Option<Money>,
    id: Option<String>,
    label: Option<String>,
    product_id: Option<String>,
    product_title: Option<String>,
    quantity: Option<f64>,
    refunded_quantity: Option<f64>,
    shippable_quantity: Option<f64>,
    shipped_quantity: Option<f64>,
    sku: Option<String>,
    subtotal: Option<Money>,
    variant_id: Option<String>,
    variant_title: Option<String>,
}

impl ReceiptLineItemBuilder {
    pub fn discount_amount(mut self, value: Money) -> Self {
        self.discount_amount = Some(value);
        self
    }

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

    pub fn refunded_quantity(mut self, value: f64) -> Self {
        self.refunded_quantity = Some(value);
        self
    }

    pub fn shippable_quantity(mut self, value: f64) -> Self {
        self.shippable_quantity = Some(value);
        self
    }

    pub fn shipped_quantity(mut self, value: f64) -> Self {
        self.shipped_quantity = Some(value);
        self
    }

    pub fn sku(mut self, value: impl Into<String>) -> Self {
        self.sku = Some(value.into());
        self
    }

    pub fn subtotal(mut self, value: Money) -> Self {
        self.subtotal = Some(value);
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

    /// Consumes the builder and constructs a [`ReceiptLineItem`].
    /// This method will fail if any of the following fields are not set:
    /// - [`quantity`](ReceiptLineItemBuilder::quantity)
    /// - [`refunded_quantity`](ReceiptLineItemBuilder::refunded_quantity)
    /// - [`shippable_quantity`](ReceiptLineItemBuilder::shippable_quantity)
    /// - [`shipped_quantity`](ReceiptLineItemBuilder::shipped_quantity)
    pub fn build(self) -> Result<ReceiptLineItem, BuildError> {
        Ok(ReceiptLineItem {
            discount_amount: self.discount_amount,
            id: self.id,
            label: self.label,
            product_id: self.product_id,
            product_title: self.product_title,
            quantity: self
                .quantity
                .ok_or_else(|| BuildError::missing_field("quantity"))?,
            refunded_quantity: self
                .refunded_quantity
                .ok_or_else(|| BuildError::missing_field("refunded_quantity"))?,
            shippable_quantity: self
                .shippable_quantity
                .ok_or_else(|| BuildError::missing_field("shippable_quantity"))?,
            shipped_quantity: self
                .shipped_quantity
                .ok_or_else(|| BuildError::missing_field("shipped_quantity"))?,
            sku: self.sku,
            subtotal: self.subtotal,
            variant_id: self.variant_id,
            variant_title: self.variant_title,
        })
    }
}
