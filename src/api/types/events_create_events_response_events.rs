pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
#[serde(transparent)]
pub struct CreateEventsResponseEvents {
    /// The events, in the order of the request.
    pub events: Vec<CreateEventsResponseEventsEventsItem>,
}

impl CreateEventsResponseEvents {
    pub fn builder() -> CreateEventsResponseEventsBuilder {
        <CreateEventsResponseEventsBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct CreateEventsResponseEventsBuilder {
    events: Option<Vec<CreateEventsResponseEventsEventsItem>>,
}

impl CreateEventsResponseEventsBuilder {
    pub fn events(mut self, value: Vec<CreateEventsResponseEventsEventsItem>) -> Self {
        self.events = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`CreateEventsResponseEvents`].
    /// This method will fail if any of the following fields are not set:
    /// - [`events`](CreateEventsResponseEventsBuilder::events)
    pub fn build(self) -> Result<CreateEventsResponseEvents, BuildError> {
        Ok(CreateEventsResponseEvents {
            events: self
                .events
                .ok_or_else(|| BuildError::missing_field("events"))?,
        })
    }
}
