pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct ChannelAccount {
    /// Account ID, prefixed `biz_`.
    #[serde(default)]
    pub id: String,
    /// Account logo image URL. `null` when the account has not set one.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub logo_url: Option<String>,
    /// Account display name.
    #[serde(default)]
    pub title: String,
}

impl ChannelAccount {
    pub fn builder() -> ChannelAccountBuilder {
        <ChannelAccountBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct ChannelAccountBuilder {
    id: Option<String>,
    logo_url: Option<String>,
    title: Option<String>,
}

impl ChannelAccountBuilder {
    pub fn id(mut self, value: impl Into<String>) -> Self {
        self.id = Some(value.into());
        self
    }

    pub fn logo_url(mut self, value: impl Into<String>) -> Self {
        self.logo_url = Some(value.into());
        self
    }

    pub fn title(mut self, value: impl Into<String>) -> Self {
        self.title = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`ChannelAccount`].
    /// This method will fail if any of the following fields are not set:
    /// - [`id`](ChannelAccountBuilder::id)
    /// - [`title`](ChannelAccountBuilder::title)
    pub fn build(self) -> Result<ChannelAccount, BuildError> {
        Ok(ChannelAccount {
            id: self.id.ok_or_else(|| BuildError::missing_field("id"))?,
            logo_url: self.logo_url,
            title: self
                .title
                .ok_or_else(|| BuildError::missing_field("title"))?,
        })
    }
}
