pub use crate::prelude::*;

/// What the event is worth, such as the price of a purchase. An event has one value.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct EventInputValue {
    /// The amount, in `unit`. Money is in major units, so 29.99 USD is `29.99`.
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers")]
    pub amount: f64,
    /// What the amount measures. Use `currency` for money.
    pub kind: EventInputValueKind,
    /// The unit of `amount`. Money takes an ISO 4217 currency code, such as `USD`. A `count` takes the thing counted in the singular, such as `seat`. Each other kind takes one of its units, such as `second`, `meter`, `byte`, `gram`, `joule`, `liter` or `square_meter`.
    #[serde(default)]
    pub unit: String,
}

impl EventInputValue {
    pub fn builder() -> EventInputValueBuilder {
        <EventInputValueBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct EventInputValueBuilder {
    amount: Option<f64>,
    kind: Option<EventInputValueKind>,
    unit: Option<String>,
}

impl EventInputValueBuilder {
    pub fn amount(mut self, value: f64) -> Self {
        self.amount = Some(value);
        self
    }

    pub fn kind(mut self, value: EventInputValueKind) -> Self {
        self.kind = Some(value);
        self
    }

    pub fn unit(mut self, value: impl Into<String>) -> Self {
        self.unit = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`EventInputValue`].
    /// This method will fail if any of the following fields are not set:
    /// - [`amount`](EventInputValueBuilder::amount)
    /// - [`kind`](EventInputValueBuilder::kind)
    /// - [`unit`](EventInputValueBuilder::unit)
    pub fn build(self) -> Result<EventInputValue, BuildError> {
        Ok(EventInputValue {
            amount: self
                .amount
                .ok_or_else(|| BuildError::missing_field("amount"))?,
            kind: self.kind.ok_or_else(|| BuildError::missing_field("kind"))?,
            unit: self.unit.ok_or_else(|| BuildError::missing_field("unit"))?,
        })
    }
}
