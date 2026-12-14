pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct CreateQuoteShipmentsRequest {
    /// The account that owns the payments, prefixed `biz_`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub account_id: Option<String>,
    /// The payment lines the parcel carries. Their shipping address is where the parcel goes.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub line_items: Option<Vec<CreateQuoteShipmentsRequestLineItemsItem>>,
    pub parcel: CreateQuoteShipmentsRequestParcel,
    pub ship_from: CreateQuoteShipmentsRequestShipFrom,
    /// Existing shipment ID, prefixed `ship_`. Omit `line_items` for an existing shipment.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub shipment_id: Option<String>,
}

impl CreateQuoteShipmentsRequest {
    pub fn builder() -> CreateQuoteShipmentsRequestBuilder {
        <CreateQuoteShipmentsRequestBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct CreateQuoteShipmentsRequestBuilder {
    account_id: Option<String>,
    line_items: Option<Vec<CreateQuoteShipmentsRequestLineItemsItem>>,
    parcel: Option<CreateQuoteShipmentsRequestParcel>,
    ship_from: Option<CreateQuoteShipmentsRequestShipFrom>,
    shipment_id: Option<String>,
}

impl CreateQuoteShipmentsRequestBuilder {
    pub fn account_id(mut self, value: impl Into<String>) -> Self {
        self.account_id = Some(value.into());
        self
    }

    pub fn line_items(mut self, value: Vec<CreateQuoteShipmentsRequestLineItemsItem>) -> Self {
        self.line_items = Some(value);
        self
    }

    pub fn parcel(mut self, value: CreateQuoteShipmentsRequestParcel) -> Self {
        self.parcel = Some(value);
        self
    }

    pub fn ship_from(mut self, value: CreateQuoteShipmentsRequestShipFrom) -> Self {
        self.ship_from = Some(value);
        self
    }

    pub fn shipment_id(mut self, value: impl Into<String>) -> Self {
        self.shipment_id = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`CreateQuoteShipmentsRequest`].
    /// This method will fail if any of the following fields are not set:
    /// - [`parcel`](CreateQuoteShipmentsRequestBuilder::parcel)
    /// - [`ship_from`](CreateQuoteShipmentsRequestBuilder::ship_from)
    pub fn build(self) -> Result<CreateQuoteShipmentsRequest, BuildError> {
        Ok(CreateQuoteShipmentsRequest {
            account_id: self.account_id,
            line_items: self.line_items,
            parcel: self
                .parcel
                .ok_or_else(|| BuildError::missing_field("parcel"))?,
            ship_from: self
                .ship_from
                .ok_or_else(|| BuildError::missing_field("ship_from"))?,
            shipment_id: self.shipment_id,
        })
    }
}
