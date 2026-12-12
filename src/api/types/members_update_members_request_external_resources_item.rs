pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct UpdateMembersRequestExternalResourcesItem {
    /// Your own external account to link the resource through, prefixed `sacc_`.
    #[serde(default)]
    pub external_account_id: String,
    /// The platform's ID for the resource, such as Slack's channel ID `C0123ABCD`.
    #[serde(default)]
    pub external_id: String,
    /// `chat` is a Slack channel.
    pub r#type: UpdateMembersRequestExternalResourcesItemType,
}

impl UpdateMembersRequestExternalResourcesItem {
    pub fn builder() -> UpdateMembersRequestExternalResourcesItemBuilder {
        <UpdateMembersRequestExternalResourcesItemBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct UpdateMembersRequestExternalResourcesItemBuilder {
    external_account_id: Option<String>,
    external_id: Option<String>,
    r#type: Option<UpdateMembersRequestExternalResourcesItemType>,
}

impl UpdateMembersRequestExternalResourcesItemBuilder {
    pub fn external_account_id(mut self, value: impl Into<String>) -> Self {
        self.external_account_id = Some(value.into());
        self
    }

    pub fn external_id(mut self, value: impl Into<String>) -> Self {
        self.external_id = Some(value.into());
        self
    }

    pub fn r#type(mut self, value: UpdateMembersRequestExternalResourcesItemType) -> Self {
        self.r#type = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`UpdateMembersRequestExternalResourcesItem`].
    /// This method will fail if any of the following fields are not set:
    /// - [`external_account_id`](UpdateMembersRequestExternalResourcesItemBuilder::external_account_id)
    /// - [`external_id`](UpdateMembersRequestExternalResourcesItemBuilder::external_id)
    /// - [`r#type`](UpdateMembersRequestExternalResourcesItemBuilder::r#type)
    pub fn build(self) -> Result<UpdateMembersRequestExternalResourcesItem, BuildError> {
        Ok(UpdateMembersRequestExternalResourcesItem {
            external_account_id: self
                .external_account_id
                .ok_or_else(|| BuildError::missing_field("external_account_id"))?,
            external_id: self
                .external_id
                .ok_or_else(|| BuildError::missing_field("external_id"))?,
            r#type: self
                .r#type
                .ok_or_else(|| BuildError::missing_field("r#type"))?,
        })
    }
}
