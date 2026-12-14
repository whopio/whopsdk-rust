pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct ShipmentRate {
    /// What the payer pays for the label.
    #[serde(default)]
    pub amount: Money,
    /// The carrier, such as `USPS`.
    #[serde(default)]
    pub carrier: String,
    /// Estimated days in transit. `null` when the carrier gives no estimate.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub estimated_days: Option<i64>,
    /// The rate id, prefixed `rate_`. Pass it as `label.rate_id` to create or update a shipment within 30 minutes.
    #[serde(default)]
    pub id: String,
    /// The rate as a person reads it, such as `USPS Ground Advantage`.
    #[serde(default)]
    pub name: String,
    /// The carrier's own name for the service, such as `GroundAdvantage`.
    #[serde(default)]
    pub service: String,
}

impl ShipmentRate {
    pub fn builder() -> ShipmentRateBuilder {
        <ShipmentRateBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct ShipmentRateBuilder {
    amount: Option<Money>,
    carrier: Option<String>,
    estimated_days: Option<i64>,
    id: Option<String>,
    name: Option<String>,
    service: Option<String>,
}

impl ShipmentRateBuilder {
    pub fn amount(mut self, value: Money) -> Self {
        self.amount = Some(value);
        self
    }

    pub fn carrier(mut self, value: impl Into<String>) -> Self {
        self.carrier = Some(value.into());
        self
    }

    pub fn estimated_days(mut self, value: i64) -> Self {
        self.estimated_days = Some(value);
        self
    }

    pub fn id(mut self, value: impl Into<String>) -> Self {
        self.id = Some(value.into());
        self
    }

    pub fn name(mut self, value: impl Into<String>) -> Self {
        self.name = Some(value.into());
        self
    }

    pub fn service(mut self, value: impl Into<String>) -> Self {
        self.service = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`ShipmentRate`].
    /// This method will fail if any of the following fields are not set:
    /// - [`amount`](ShipmentRateBuilder::amount)
    /// - [`carrier`](ShipmentRateBuilder::carrier)
    /// - [`id`](ShipmentRateBuilder::id)
    /// - [`name`](ShipmentRateBuilder::name)
    /// - [`service`](ShipmentRateBuilder::service)
    pub fn build(self) -> Result<ShipmentRate, BuildError> {
        Ok(ShipmentRate {
            amount: self
                .amount
                .ok_or_else(|| BuildError::missing_field("amount"))?,
            carrier: self
                .carrier
                .ok_or_else(|| BuildError::missing_field("carrier"))?,
            estimated_days: self.estimated_days,
            id: self.id.ok_or_else(|| BuildError::missing_field("id"))?,
            name: self.name.ok_or_else(|| BuildError::missing_field("name"))?,
            service: self
                .service
                .ok_or_else(|| BuildError::missing_field("service"))?,
        })
    }
}
