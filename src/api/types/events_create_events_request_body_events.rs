pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
#[serde(transparent)]
pub struct CreateEventsRequestBodyEvents {
    /// The events, up to 100, with up to 1,000 `items` in all. Whop accepts all of them or none.
    pub events: Vec<EventInput>,
}

impl CreateEventsRequestBodyEvents {
    pub fn builder() -> CreateEventsRequestBodyEventsBuilder {
        <CreateEventsRequestBodyEventsBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct CreateEventsRequestBodyEventsBuilder {
    events: Option<Vec<EventInput>>,
}

impl CreateEventsRequestBodyEventsBuilder {
    pub fn events(mut self, value: Vec<EventInput>) -> Self {
        self.events = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`CreateEventsRequestBodyEvents`].
    /// This method will fail if any of the following fields are not set:
    /// - [`events`](CreateEventsRequestBodyEventsBuilder::events)
    pub fn build(self) -> Result<CreateEventsRequestBodyEvents, BuildError> {
        Ok(CreateEventsRequestBodyEvents {
            events: self
                .events
                .ok_or_else(|| BuildError::missing_field("events"))?,
        })
    }
}
