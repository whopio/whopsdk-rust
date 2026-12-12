pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct ExternalAccountResource {
    /// The platform's ID for the resource, such as Slack's channel ID `C0123ABCD`. Pass it with `type` and the account's ID in `external_resources` on `PATCH /members/{id}` to link a customer to it.
    #[serde(default)]
    pub external_id: String,
    /// The resource's name, such as the Slack channel's name without the `#`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    /// For a `chat`, whether the Slack channel is shared with another Slack workspace (Slack Connect). Only a shared channel can be linked to a customer. `null` for other types.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub shared: Option<bool>,
    /// What the resource is. `chat` is a channel or group chat, such as a Slack channel.
    pub r#type: ExternalAccountResourceType,
}

impl ExternalAccountResource {
    pub fn builder() -> ExternalAccountResourceBuilder {
        <ExternalAccountResourceBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct ExternalAccountResourceBuilder {
    external_id: Option<String>,
    name: Option<String>,
    shared: Option<bool>,
    r#type: Option<ExternalAccountResourceType>,
}

impl ExternalAccountResourceBuilder {
    pub fn external_id(mut self, value: impl Into<String>) -> Self {
        self.external_id = Some(value.into());
        self
    }

    pub fn name(mut self, value: impl Into<String>) -> Self {
        self.name = Some(value.into());
        self
    }

    pub fn shared(mut self, value: bool) -> Self {
        self.shared = Some(value);
        self
    }

    pub fn r#type(mut self, value: ExternalAccountResourceType) -> Self {
        self.r#type = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`ExternalAccountResource`].
    /// This method will fail if any of the following fields are not set:
    /// - [`external_id`](ExternalAccountResourceBuilder::external_id)
    /// - [`r#type`](ExternalAccountResourceBuilder::r#type)
    pub fn build(self) -> Result<ExternalAccountResource, BuildError> {
        Ok(ExternalAccountResource {
            external_id: self
                .external_id
                .ok_or_else(|| BuildError::missing_field("external_id"))?,
            name: self.name,
            shared: self.shared,
            r#type: self
                .r#type
                .ok_or_else(|| BuildError::missing_field("r#type"))?,
        })
    }
}
