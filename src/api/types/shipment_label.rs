pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct ShipmentLabel {
    /// Price of the label, including postage and the label fee. `null` for external labels and buyers.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub amount: Option<Money>,
    /// Carrier for the selected rate or external tracking number. `null` until a tracking update identifies the external carrier.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub carrier: Option<String>,
    /// Checkout configuration ID, prefixed `ch_`. Pass it as `checkout_configuration` to create a checkout session. `null` unless the label awaits payment and you have `shipment:create`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub checkout_configuration_id: Option<String>,
    /// The file format of the label at `label_url`. `null` for an external label and until purchased.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub label_format: Option<ShipmentLabelLabelFormat>,
    /// A URL to download the 4x6 label. `null` for an external label and until purchased.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub label_url: Option<String>,
    /// Payment ID for the label, prefixed `pay_`. `null` before payment, for external labels and for buyers.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub payment_id: Option<String>,
    /// The datetime the label was purchased (ISO 8601). `null` for an external label and until purchased.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub purchased_at: Option<String>,
    /// Whop Shipping account ID for the payment element, prefixed `biz_`. `null` unless the label awaits payment and you have `shipment:create`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub seller_account_id: Option<String>,
    /// Carrier service for the selected rate. `null` for external labels and buyers.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub service: Option<String>,
    /// The address the parcel ships from. `null` for an external label.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ship_from: Option<ShipmentLabelAddress>,
    /// `whop` for a label bought through Whop, `external` for a tracking number added directly.
    pub source: ShipmentLabelSource,
    /// `awaiting_payment` until you pay for the label. `purchasing` while Whop buys the label. `purchased` once the label exists, and always for an external label. `voiding` while Whop waits for the carrier to refund a void. `voided` after a refund.
    pub status: ShipmentLabelStatus,
    /// The carrier-assigned tracking number used to look up shipment progress. `null` while a label is still being purchased.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tracking_number: Option<String>,
    /// A customer-facing URL to track this shipment's progress. `null` while a label is still being purchased.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tracking_url: Option<String>,
    /// Variant ID for the selected price, prefixed `plan_`. Use it to render the payment element. `null` unless the label awaits payment and you have `shipment:create`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub variant_id: Option<String>,
}

impl ShipmentLabel {
    pub fn builder() -> ShipmentLabelBuilder {
        <ShipmentLabelBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct ShipmentLabelBuilder {
    amount: Option<Money>,
    carrier: Option<String>,
    checkout_configuration_id: Option<String>,
    label_format: Option<ShipmentLabelLabelFormat>,
    label_url: Option<String>,
    payment_id: Option<String>,
    purchased_at: Option<String>,
    seller_account_id: Option<String>,
    service: Option<String>,
    ship_from: Option<ShipmentLabelAddress>,
    source: Option<ShipmentLabelSource>,
    status: Option<ShipmentLabelStatus>,
    tracking_number: Option<String>,
    tracking_url: Option<String>,
    variant_id: Option<String>,
}

impl ShipmentLabelBuilder {
    pub fn amount(mut self, value: Money) -> Self {
        self.amount = Some(value);
        self
    }

    pub fn carrier(mut self, value: impl Into<String>) -> Self {
        self.carrier = Some(value.into());
        self
    }

    pub fn checkout_configuration_id(mut self, value: impl Into<String>) -> Self {
        self.checkout_configuration_id = Some(value.into());
        self
    }

    pub fn label_format(mut self, value: ShipmentLabelLabelFormat) -> Self {
        self.label_format = Some(value);
        self
    }

    pub fn label_url(mut self, value: impl Into<String>) -> Self {
        self.label_url = Some(value.into());
        self
    }

    pub fn payment_id(mut self, value: impl Into<String>) -> Self {
        self.payment_id = Some(value.into());
        self
    }

    pub fn purchased_at(mut self, value: impl Into<String>) -> Self {
        self.purchased_at = Some(value.into());
        self
    }

    pub fn seller_account_id(mut self, value: impl Into<String>) -> Self {
        self.seller_account_id = Some(value.into());
        self
    }

    pub fn service(mut self, value: impl Into<String>) -> Self {
        self.service = Some(value.into());
        self
    }

    pub fn ship_from(mut self, value: ShipmentLabelAddress) -> Self {
        self.ship_from = Some(value);
        self
    }

    pub fn source(mut self, value: ShipmentLabelSource) -> Self {
        self.source = Some(value);
        self
    }

    pub fn status(mut self, value: ShipmentLabelStatus) -> Self {
        self.status = Some(value);
        self
    }

    pub fn tracking_number(mut self, value: impl Into<String>) -> Self {
        self.tracking_number = Some(value.into());
        self
    }

    pub fn tracking_url(mut self, value: impl Into<String>) -> Self {
        self.tracking_url = Some(value.into());
        self
    }

    pub fn variant_id(mut self, value: impl Into<String>) -> Self {
        self.variant_id = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`ShipmentLabel`].
    /// This method will fail if any of the following fields are not set:
    /// - [`source`](ShipmentLabelBuilder::source)
    /// - [`status`](ShipmentLabelBuilder::status)
    pub fn build(self) -> Result<ShipmentLabel, BuildError> {
        Ok(ShipmentLabel {
            amount: self.amount,
            carrier: self.carrier,
            checkout_configuration_id: self.checkout_configuration_id,
            label_format: self.label_format,
            label_url: self.label_url,
            payment_id: self.payment_id,
            purchased_at: self.purchased_at,
            seller_account_id: self.seller_account_id,
            service: self.service,
            ship_from: self.ship_from,
            source: self
                .source
                .ok_or_else(|| BuildError::missing_field("source"))?,
            status: self
                .status
                .ok_or_else(|| BuildError::missing_field("status"))?,
            tracking_number: self.tracking_number,
            tracking_url: self.tracking_url,
            variant_id: self.variant_id,
        })
    }
}
