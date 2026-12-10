pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct EventInputItemsItem {
    /// How many units. Leave it out for one unit.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub quantity: Option<i64>,
    /// The thing in the line, such as a variant.
    #[serde(default)]
    pub resource: EventInputItemsItemResource,
    /// The name of the thing. Send it only for a thing outside Whop.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub title: Option<String>,
    /// What the line is worth for all its units, in the kind and the unit of the event's `value`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub value: Option<EventInputItemsItemValue>,
}

impl EventInputItemsItem {
    pub fn builder() -> EventInputItemsItemBuilder {
        <EventInputItemsItemBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct EventInputItemsItemBuilder {
    quantity: Option<i64>,
    resource: Option<EventInputItemsItemResource>,
    title: Option<String>,
    value: Option<EventInputItemsItemValue>,
}

impl EventInputItemsItemBuilder {
    pub fn quantity(mut self, value: i64) -> Self {
        self.quantity = Some(value);
        self
    }

    pub fn resource(mut self, value: EventInputItemsItemResource) -> Self {
        self.resource = Some(value);
        self
    }

    pub fn title(mut self, value: impl Into<String>) -> Self {
        self.title = Some(value.into());
        self
    }

    pub fn value(mut self, value: EventInputItemsItemValue) -> Self {
        self.value = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`EventInputItemsItem`].
    /// This method will fail if any of the following fields are not set:
    /// - [`resource`](EventInputItemsItemBuilder::resource)
    pub fn build(self) -> Result<EventInputItemsItem, BuildError> {
        Ok(EventInputItemsItem {
            quantity: self.quantity,
            resource: self
                .resource
                .ok_or_else(|| BuildError::missing_field("resource"))?,
            title: self.title,
            value: self.value,
        })
    }
}
