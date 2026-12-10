pub use crate::prelude::*;

/// The software that the actor used.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct EventInputClient {
    /// The kind of software.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub r#type: Option<EventInputClientType>,
    /// The version of the app, or the release of the web build, such as `4.12.0`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub version: Option<String>,
}

impl EventInputClient {
    pub fn builder() -> EventInputClientBuilder {
        <EventInputClientBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct EventInputClientBuilder {
    r#type: Option<EventInputClientType>,
    version: Option<String>,
}

impl EventInputClientBuilder {
    pub fn r#type(mut self, value: EventInputClientType) -> Self {
        self.r#type = Some(value);
        self
    }

    pub fn version(mut self, value: impl Into<String>) -> Self {
        self.version = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`EventInputClient`].
    pub fn build(self) -> Result<EventInputClient, BuildError> {
        Ok(EventInputClient {
            r#type: self.r#type,
            version: self.version,
        })
    }
}
