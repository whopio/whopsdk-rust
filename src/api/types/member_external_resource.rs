pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct MemberExternalResource {
    /// The external account the resource is linked through, prefixed `sacc_`.
    #[serde(default)]
    pub external_account_id: String,
    /// The platform's ID for the resource, such as Slack's channel ID `C0123ABCD`.
    #[serde(default)]
    pub external_id: String,
    /// The teammate whose external account the resource is linked through. Replies to the customer post in Slack as them.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub linked_by_user_id: Option<String>,
    /// The resource's name when it was linked, such as the Slack channel's name without the `#`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    /// What the resource is. `chat` is a channel or group chat, such as a Slack channel. The customer's messages there land in their support chat, and replies go back to it.
    pub r#type: MemberExternalResourceType,
}

impl MemberExternalResource {
    pub fn builder() -> MemberExternalResourceBuilder {
        <MemberExternalResourceBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct MemberExternalResourceBuilder {
    external_account_id: Option<String>,
    external_id: Option<String>,
    linked_by_user_id: Option<String>,
    name: Option<String>,
    r#type: Option<MemberExternalResourceType>,
}

impl MemberExternalResourceBuilder {
    pub fn external_account_id(mut self, value: impl Into<String>) -> Self {
        self.external_account_id = Some(value.into());
        self
    }

    pub fn external_id(mut self, value: impl Into<String>) -> Self {
        self.external_id = Some(value.into());
        self
    }

    pub fn linked_by_user_id(mut self, value: impl Into<String>) -> Self {
        self.linked_by_user_id = Some(value.into());
        self
    }

    pub fn name(mut self, value: impl Into<String>) -> Self {
        self.name = Some(value.into());
        self
    }

    pub fn r#type(mut self, value: MemberExternalResourceType) -> Self {
        self.r#type = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`MemberExternalResource`].
    /// This method will fail if any of the following fields are not set:
    /// - [`external_account_id`](MemberExternalResourceBuilder::external_account_id)
    /// - [`external_id`](MemberExternalResourceBuilder::external_id)
    /// - [`r#type`](MemberExternalResourceBuilder::r#type)
    pub fn build(self) -> Result<MemberExternalResource, BuildError> {
        Ok(MemberExternalResource {
            external_account_id: self
                .external_account_id
                .ok_or_else(|| BuildError::missing_field("external_account_id"))?,
            external_id: self
                .external_id
                .ok_or_else(|| BuildError::missing_field("external_id"))?,
            linked_by_user_id: self.linked_by_user_id,
            name: self.name,
            r#type: self
                .r#type
                .ok_or_else(|| BuildError::missing_field("r#type"))?,
        })
    }
}
