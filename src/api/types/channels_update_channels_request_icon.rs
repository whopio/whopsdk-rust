pub use crate::prelude::*;

/// Image file for community or group private channels. Group icons: up to 5 MB. Sets the experience logo, if any, or the channel icon. `null` restores the app icon for experience-backed channels. Otherwise, `null` clears the channel icon.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct UpdateChannelsRequestIcon {
    /// File ID, prefixed `file_`.
    #[serde(default)]
    pub id: String,
}

impl UpdateChannelsRequestIcon {
    pub fn builder() -> UpdateChannelsRequestIconBuilder {
        <UpdateChannelsRequestIconBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct UpdateChannelsRequestIconBuilder {
    id: Option<String>,
}

impl UpdateChannelsRequestIconBuilder {
    pub fn id(mut self, value: impl Into<String>) -> Self {
        self.id = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`UpdateChannelsRequestIcon`].
    /// This method will fail if any of the following fields are not set:
    /// - [`id`](UpdateChannelsRequestIconBuilder::id)
    pub fn build(self) -> Result<UpdateChannelsRequestIcon, BuildError> {
        Ok(UpdateChannelsRequestIcon {
            id: self.id.ok_or_else(|| BuildError::missing_field("id"))?,
        })
    }
}
