pub use crate::prelude::*;

/// The thing in the line, such as a variant.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct EventInputItemsItemResource {
    /// The ID of the thing. A Whop thing takes its Whop ID, such as `prod_xxxxxxxxxxxxx`. A thing outside Whop takes the ID from your own system.
    #[serde(default)]
    pub id: String,
    /// The kind of thing, in snake_case, such as `product`, `variant` or `payment`. A thing outside Whop takes your own name for its kind, such as `sku`.
    #[serde(default)]
    pub resource_type: String,
}

impl EventInputItemsItemResource {
    pub fn builder() -> EventInputItemsItemResourceBuilder {
        <EventInputItemsItemResourceBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct EventInputItemsItemResourceBuilder {
    id: Option<String>,
    resource_type: Option<String>,
}

impl EventInputItemsItemResourceBuilder {
    pub fn id(mut self, value: impl Into<String>) -> Self {
        self.id = Some(value.into());
        self
    }

    pub fn resource_type(mut self, value: impl Into<String>) -> Self {
        self.resource_type = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`EventInputItemsItemResource`].
    /// This method will fail if any of the following fields are not set:
    /// - [`id`](EventInputItemsItemResourceBuilder::id)
    /// - [`resource_type`](EventInputItemsItemResourceBuilder::resource_type)
    pub fn build(self) -> Result<EventInputItemsItemResource, BuildError> {
        Ok(EventInputItemsItemResource {
            id: self.id.ok_or_else(|| BuildError::missing_field("id"))?,
            resource_type: self
                .resource_type
                .ok_or_else(|| BuildError::missing_field("resource_type"))?,
        })
    }
}
