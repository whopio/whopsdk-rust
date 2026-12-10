pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
#[serde(transparent)]
pub struct CreateEventsResponseId {
    /// The ID of the event, prefixed `evnt_`.
    pub id: String,
}

impl CreateEventsResponseId {
    pub fn builder() -> CreateEventsResponseIdBuilder {
        <CreateEventsResponseIdBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct CreateEventsResponseIdBuilder {
    id: Option<String>,
}

impl CreateEventsResponseIdBuilder {
    pub fn id(mut self, value: impl Into<String>) -> Self {
        self.id = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`CreateEventsResponseId`].
    /// This method will fail if any of the following fields are not set:
    /// - [`id`](CreateEventsResponseIdBuilder::id)
    pub fn build(self) -> Result<CreateEventsResponseId, BuildError> {
        Ok(CreateEventsResponseId {
            id: self.id.ok_or_else(|| BuildError::missing_field("id"))?,
        })
    }
}
