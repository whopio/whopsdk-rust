pub use crate::prelude::*;

/// What the line is worth for all its units, in the kind and the unit of the event's `value`.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct EventInputItemsItemValue {
    /// The amount, in `unit`. Money is in major units, so 29.99 USD is `29.99`.
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers")]
    pub amount: f64,
    /// What the amount measures. Use `currency` for money.
    pub kind: EventInputItemsItemValueKind,
    /// The unit of `amount`. Money takes an ISO 4217 currency code, such as `USD`. A `count` takes the thing counted in the singular, such as `seat`. Each other kind takes one of its units, such as `second`, `meter`, `byte`, `gram`, `joule`, `liter` or `square_meter`.
    #[serde(default)]
    pub unit: String,
}

impl EventInputItemsItemValue {
    pub fn builder() -> EventInputItemsItemValueBuilder {
        <EventInputItemsItemValueBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct EventInputItemsItemValueBuilder {
    amount: Option<f64>,
    kind: Option<EventInputItemsItemValueKind>,
    unit: Option<String>,
}

impl EventInputItemsItemValueBuilder {
    pub fn amount(mut self, value: f64) -> Self {
        self.amount = Some(value);
        self
    }

    pub fn kind(mut self, value: EventInputItemsItemValueKind) -> Self {
        self.kind = Some(value);
        self
    }

    pub fn unit(mut self, value: impl Into<String>) -> Self {
        self.unit = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`EventInputItemsItemValue`].
    /// This method will fail if any of the following fields are not set:
    /// - [`amount`](EventInputItemsItemValueBuilder::amount)
    /// - [`kind`](EventInputItemsItemValueBuilder::kind)
    /// - [`unit`](EventInputItemsItemValueBuilder::unit)
    pub fn build(self) -> Result<EventInputItemsItemValue, BuildError> {
        Ok(EventInputItemsItemValue {
            amount: self
                .amount
                .ok_or_else(|| BuildError::missing_field("amount"))?,
            kind: self.kind.ok_or_else(|| BuildError::missing_field("kind"))?,
            unit: self.unit.ok_or_else(|| BuildError::missing_field("unit"))?,
        })
    }
}
