pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct InvoiceLineItem {
    /// Text shown under the item on the invoice, its email, and its PDF, read from the variant's `description`. A custom charge sets it with the item's `description`. A product variant keeps its own. Null when the variant has none or has since been deleted.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    /// Everything taken off this item, in the payment's `currency`: its `item_discount_amount` plus its share of the invoice's own discount. Null when no discount was recorded.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub discount_amount: Option<Money>,
    /// Line item ID, prefixed `li_`. Null when the payment predates item snapshots and the item is read from the payment's variant.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<String>,
    /// The part of `unit_amount` that is a recurring variant's one-time upfront fee, the variant's `initial_price`, charged on this invoice only. The rest of `unit_amount` is the first billing period. A trial has no first-period charge. Null for one-time items, renewal invoices, items with no upfront fee, and items whose variant prices changed after the invoice was priced.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub initial_price: Option<Money>,
    /// The amount taken off this item by itself, set with the item's `discount_amount` when the invoice was written, in the payment's `currency`. `0` when the item has none.
    #[serde(default)]
    pub item_discount_amount: Money,
    /// The item's name as shown at checkout (the product title, else the variant title).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub label: Option<String>,
    /// The product the variant belongs to, prefixed `prod_`. Null for a variant with no product.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub product_id: Option<String>,
    /// How many units were bought.
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers")]
    pub quantity: f64,
    /// `unit_amount` times `quantity`, before discounts and tax, in the payment's `currency`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub subtotal: Option<Money>,
    /// The tax collected on this item, in the payment's `currency`. Null when no tax was recorded.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tax_amount: Option<Money>,
    /// Free trial days before this recurring item's first renewal charge, from the variant's `trial_period_days`. The invoice then bills only the variant's `initial_price` for the item. `null` for one-time items and renewal invoices, and when the customer already had a subscription to the variant.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub trial_period_days: Option<i64>,
    /// The saved price of one unit before discounts, in the payment's `currency`. Creating or replacing recurring items includes the upfront fee, plus the first billing period unless the item starts with a trial. Renewal invoices exclude the upfront fee. Other edits preserve saved prices. Null when the payment recorded no price.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub unit_amount: Option<Money>,
    /// The variant bought, prefixed `plan_`. Null when the variant has since been deleted.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub variant_id: Option<String>,
}

impl InvoiceLineItem {
    pub fn builder() -> InvoiceLineItemBuilder {
        <InvoiceLineItemBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct InvoiceLineItemBuilder {
    description: Option<String>,
    discount_amount: Option<Money>,
    id: Option<String>,
    initial_price: Option<Money>,
    item_discount_amount: Option<Money>,
    label: Option<String>,
    product_id: Option<String>,
    quantity: Option<f64>,
    subtotal: Option<Money>,
    tax_amount: Option<Money>,
    trial_period_days: Option<i64>,
    unit_amount: Option<Money>,
    variant_id: Option<String>,
}

impl InvoiceLineItemBuilder {
    pub fn description(mut self, value: impl Into<String>) -> Self {
        self.description = Some(value.into());
        self
    }

    pub fn discount_amount(mut self, value: Money) -> Self {
        self.discount_amount = Some(value);
        self
    }

    pub fn id(mut self, value: impl Into<String>) -> Self {
        self.id = Some(value.into());
        self
    }

    pub fn initial_price(mut self, value: Money) -> Self {
        self.initial_price = Some(value);
        self
    }

    pub fn item_discount_amount(mut self, value: Money) -> Self {
        self.item_discount_amount = Some(value);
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

    pub fn quantity(mut self, value: f64) -> Self {
        self.quantity = Some(value);
        self
    }

    pub fn subtotal(mut self, value: Money) -> Self {
        self.subtotal = Some(value);
        self
    }

    pub fn tax_amount(mut self, value: Money) -> Self {
        self.tax_amount = Some(value);
        self
    }

    pub fn trial_period_days(mut self, value: i64) -> Self {
        self.trial_period_days = Some(value);
        self
    }

    pub fn unit_amount(mut self, value: Money) -> Self {
        self.unit_amount = Some(value);
        self
    }

    pub fn variant_id(mut self, value: impl Into<String>) -> Self {
        self.variant_id = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`InvoiceLineItem`].
    /// This method will fail if any of the following fields are not set:
    /// - [`item_discount_amount`](InvoiceLineItemBuilder::item_discount_amount)
    /// - [`quantity`](InvoiceLineItemBuilder::quantity)
    pub fn build(self) -> Result<InvoiceLineItem, BuildError> {
        Ok(InvoiceLineItem {
            description: self.description,
            discount_amount: self.discount_amount,
            id: self.id,
            initial_price: self.initial_price,
            item_discount_amount: self
                .item_discount_amount
                .ok_or_else(|| BuildError::missing_field("item_discount_amount"))?,
            label: self.label,
            product_id: self.product_id,
            quantity: self
                .quantity
                .ok_or_else(|| BuildError::missing_field("quantity"))?,
            subtotal: self.subtotal,
            tax_amount: self.tax_amount,
            trial_period_days: self.trial_period_days,
            unit_amount: self.unit_amount,
            variant_id: self.variant_id,
        })
    }
}
