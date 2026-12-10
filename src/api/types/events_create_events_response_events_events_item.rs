pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct CreateEventsResponseEventsEventsItem {
    /// The ID of the event, prefixed `evnt_`.
    #[serde(default)]
    pub id: String,
}

impl CreateEventsResponseEventsEventsItem {
    pub fn builder() -> CreateEventsResponseEventsEventsItemBuilder {
        <CreateEventsResponseEventsEventsItemBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct CreateEventsResponseEventsEventsItemBuilder {
    id: Option<String>,
}

impl CreateEventsResponseEventsEventsItemBuilder {
    pub fn id(mut self, value: impl Into<String>) -> Self {
        self.id = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`CreateEventsResponseEventsEventsItem`].
    /// This method will fail if any of the following fields are not set:
    /// - [`id`](CreateEventsResponseEventsEventsItemBuilder::id)
    pub fn build(self) -> Result<CreateEventsResponseEventsEventsItem, BuildError> {
        Ok(CreateEventsResponseEventsEventsItem {
            id: self.id.ok_or_else(|| BuildError::missing_field("id"))?,
        })
    }
}
