pub use crate::prelude::*;

/// The library that built the event.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct EventInputSource {
    /// The name of the library, such as `whop-pixel`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub library: Option<String>,
    /// The version of the library.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub library_version: Option<String>,
}

impl EventInputSource {
    pub fn builder() -> EventInputSourceBuilder {
        <EventInputSourceBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct EventInputSourceBuilder {
    library: Option<String>,
    library_version: Option<String>,
}

impl EventInputSourceBuilder {
    pub fn library(mut self, value: impl Into<String>) -> Self {
        self.library = Some(value.into());
        self
    }

    pub fn library_version(mut self, value: impl Into<String>) -> Self {
        self.library_version = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`EventInputSource`].
    pub fn build(self) -> Result<EventInputSource, BuildError> {
        Ok(EventInputSource {
            library: self.library,
            library_version: self.library_version,
        })
    }
}
