pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct Shipment {
    /// The account that owns this shipment, prefixed `biz_`.
    #[serde(default)]
    pub account_id: String,
    #[serde(default)]
    pub checkpoints: Vec<ShipmentCheckpoint>,
    /// The datetime the shipment was created (ISO 8601).
    #[serde(default)]
    pub created_at: String,
    /// Shipment ID, prefixed `ship_`.
    #[serde(default)]
    pub id: String,
    /// The shipment's label with its tracking number, carrier and tracking URL, whether it was bought through Whop or added with a tracking number. `null` for a shipment with no label.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub label: Option<ShipmentLabel>,
    #[serde(default)]
    pub line_items: Vec<ShipmentLineItem>,
    /// The membership of the order this parcel ships, prefixed `mem_`. `null` when the payment has no membership.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub membership_id: Option<String>,
    /// The parcel the shipment was packed in. `null` for a shipment with no Whop label.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub parcel: Option<ShipmentLabelParcel>,
    #[serde(default)]
    pub payment_ids: Vec<String>,
    /// The product bought with the payment this shipment fulfills. `null` when the payment has no product.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub product: Option<ShipmentProduct>,
    /// The current delivery status of this shipment.
    pub status: ShipmentStatus,
    /// The datetime the shipment was last updated (ISO 8601).
    #[serde(default)]
    pub updated_at: String,
}

impl Shipment {
    pub fn builder() -> ShipmentBuilder {
        <ShipmentBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct ShipmentBuilder {
    account_id: Option<String>,
    checkpoints: Option<Vec<ShipmentCheckpoint>>,
    created_at: Option<String>,
    id: Option<String>,
    label: Option<ShipmentLabel>,
    line_items: Option<Vec<ShipmentLineItem>>,
    membership_id: Option<String>,
    parcel: Option<ShipmentLabelParcel>,
    payment_ids: Option<Vec<String>>,
    product: Option<ShipmentProduct>,
    status: Option<ShipmentStatus>,
    updated_at: Option<String>,
}

impl ShipmentBuilder {
    pub fn account_id(mut self, value: impl Into<String>) -> Self {
        self.account_id = Some(value.into());
        self
    }

    pub fn checkpoints(mut self, value: Vec<ShipmentCheckpoint>) -> Self {
        self.checkpoints = Some(value);
        self
    }

    pub fn created_at(mut self, value: impl Into<String>) -> Self {
        self.created_at = Some(value.into());
        self
    }

    pub fn id(mut self, value: impl Into<String>) -> Self {
        self.id = Some(value.into());
        self
    }

    pub fn label(mut self, value: ShipmentLabel) -> Self {
        self.label = Some(value);
        self
    }

    pub fn line_items(mut self, value: Vec<ShipmentLineItem>) -> Self {
        self.line_items = Some(value);
        self
    }

    pub fn membership_id(mut self, value: impl Into<String>) -> Self {
        self.membership_id = Some(value.into());
        self
    }

    pub fn parcel(mut self, value: ShipmentLabelParcel) -> Self {
        self.parcel = Some(value);
        self
    }

    pub fn payment_ids(mut self, value: Vec<String>) -> Self {
        self.payment_ids = Some(value);
        self
    }

    pub fn product(mut self, value: ShipmentProduct) -> Self {
        self.product = Some(value);
        self
    }

    pub fn status(mut self, value: ShipmentStatus) -> Self {
        self.status = Some(value);
        self
    }

    pub fn updated_at(mut self, value: impl Into<String>) -> Self {
        self.updated_at = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`Shipment`].
    /// This method will fail if any of the following fields are not set:
    /// - [`account_id`](ShipmentBuilder::account_id)
    /// - [`checkpoints`](ShipmentBuilder::checkpoints)
    /// - [`created_at`](ShipmentBuilder::created_at)
    /// - [`id`](ShipmentBuilder::id)
    /// - [`line_items`](ShipmentBuilder::line_items)
    /// - [`payment_ids`](ShipmentBuilder::payment_ids)
    /// - [`status`](ShipmentBuilder::status)
    /// - [`updated_at`](ShipmentBuilder::updated_at)
    pub fn build(self) -> Result<Shipment, BuildError> {
        Ok(Shipment {
            account_id: self
                .account_id
                .ok_or_else(|| BuildError::missing_field("account_id"))?,
            checkpoints: self
                .checkpoints
                .ok_or_else(|| BuildError::missing_field("checkpoints"))?,
            created_at: self
                .created_at
                .ok_or_else(|| BuildError::missing_field("created_at"))?,
            id: self.id.ok_or_else(|| BuildError::missing_field("id"))?,
            label: self.label,
            line_items: self
                .line_items
                .ok_or_else(|| BuildError::missing_field("line_items"))?,
            membership_id: self.membership_id,
            parcel: self.parcel,
            payment_ids: self
                .payment_ids
                .ok_or_else(|| BuildError::missing_field("payment_ids"))?,
            product: self.product,
            status: self
                .status
                .ok_or_else(|| BuildError::missing_field("status"))?,
            updated_at: self
                .updated_at
                .ok_or_else(|| BuildError::missing_field("updated_at"))?,
        })
    }
}
