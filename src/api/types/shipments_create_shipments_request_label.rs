pub use crate::prelude::*;

/// Pass exactly one of `tracking_number` or `rate_id`.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct CreateShipmentsRequestLabel {
    /// Rate ID from Create Shipment Quote, prefixed `rate_`. The rate expires after 30 minutes.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub rate_id: Option<String>,
    /// Carrier tracking number for an external label.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tracking_number: Option<String>,
}

impl CreateShipmentsRequestLabel {
    pub fn builder() -> CreateShipmentsRequestLabelBuilder {
        <CreateShipmentsRequestLabelBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct CreateShipmentsRequestLabelBuilder {
    rate_id: Option<String>,
    tracking_number: Option<String>,
}

impl CreateShipmentsRequestLabelBuilder {
    pub fn rate_id(mut self, value: impl Into<String>) -> Self {
        self.rate_id = Some(value.into());
        self
    }

    pub fn tracking_number(mut self, value: impl Into<String>) -> Self {
        self.tracking_number = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`CreateShipmentsRequestLabel`].
    pub fn build(self) -> Result<CreateShipmentsRequestLabel, BuildError> {
        Ok(CreateShipmentsRequestLabel {
            rate_id: self.rate_id,
            tracking_number: self.tracking_number,
        })
    }
}
