pub use crate::prelude::*;

/// The main thing that the actor acted on, such as the product of a product page.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct EventInputSubject {
    /// The ID of the thing. A Whop thing takes its Whop ID, such as `prod_xxxxxxxxxxxxx`. A thing outside Whop takes the ID from your own system.
    #[serde(default)]
    pub id: String,
    /// The kind of thing, in snake_case, such as `product`, `variant` or `payment`. A thing outside Whop takes your own name for its kind, such as `sku`.
    #[serde(default)]
    pub resource_type: String,
}

impl EventInputSubject {
    pub fn builder() -> EventInputSubjectBuilder {
        <EventInputSubjectBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct EventInputSubjectBuilder {
    id: Option<String>,
    resource_type: Option<String>,
}

impl EventInputSubjectBuilder {
    pub fn id(mut self, value: impl Into<String>) -> Self {
        self.id = Some(value.into());
        self
    }

    pub fn resource_type(mut self, value: impl Into<String>) -> Self {
        self.resource_type = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`EventInputSubject`].
    /// This method will fail if any of the following fields are not set:
    /// - [`id`](EventInputSubjectBuilder::id)
    /// - [`resource_type`](EventInputSubjectBuilder::resource_type)
    pub fn build(self) -> Result<EventInputSubject, BuildError> {
        Ok(EventInputSubject {
            id: self.id.ok_or_else(|| BuildError::missing_field("id"))?,
            resource_type: self
                .resource_type
                .ok_or_else(|| BuildError::missing_field("resource_type"))?,
        })
    }
}
