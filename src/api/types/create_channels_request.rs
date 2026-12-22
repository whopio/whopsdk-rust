pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct CreateChannelsRequest {
    /// Owning account ID, prefixed `biz_`. Accepted for all channel kinds. Required for community and support channels unless supplied by the credential's account context.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub account_id: Option<String>,
    /// Create a Chat experience for the community channel. Defaults to false, or true when product_id is supplied.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub create_experience: Option<bool>,
    /// Customer ID, prefixed `user_`. Support channels only; requires support management permission. Omit to open your own support conversation.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub customer_user_id: Option<String>,
    /// Your own identifier for the channel, for any channel kind. It must be unique among the account's live channels, and it requires an owning account. If a live channel on the account already has it, that channel is returned with status `200`. Another kind of channel with it returns `409`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub external_id: Option<String>,
    /// Image file for a new community channel or a private channel with at least two participant IDs. Group icons: up to 5 MB. Also sets its experience logo, if any.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub icon: Option<CreateChannelsRequestIcon>,
    /// Channel kind. `private`: one-to-one or group chat. `community`: account-owned chat. `support`: account/customer conversation.
    pub kind: CreateChannelsRequestKind,
    /// Display name for a new channel and its Chat experience, if any.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    /// Whether app notifications are on for any channel kind. Webhooks fire either way. Defaults to `true`. Used only when a channel is created; change an existing channel with `PATCH /channels/:id`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub notifications_enabled: Option<bool>,
    /// Other participant IDs, prefixed `user_`, excluding the sender. Required for private channels and accepted only for them. One ID creates a one-to-one conversation; more create a group.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub participant_user_ids: Option<Vec<String>>,
    /// Product ID, prefixed `prod_`, for a community channel. Must belong to the owning account. Requires `experience:attach`. Omit for no product attachment.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub product_id: Option<String>,
    /// Sender ID, prefixed `user_`. Private channels only. Required for account API keys; omit when authenticating as a user. Requires channel management permission on the account.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sender_user_id: Option<String>,
}

impl CreateChannelsRequest {
    pub fn builder() -> CreateChannelsRequestBuilder {
        <CreateChannelsRequestBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct CreateChannelsRequestBuilder {
    account_id: Option<String>,
    create_experience: Option<bool>,
    customer_user_id: Option<String>,
    external_id: Option<String>,
    icon: Option<CreateChannelsRequestIcon>,
    kind: Option<CreateChannelsRequestKind>,
    name: Option<String>,
    notifications_enabled: Option<bool>,
    participant_user_ids: Option<Vec<String>>,
    product_id: Option<String>,
    sender_user_id: Option<String>,
}

impl CreateChannelsRequestBuilder {
    pub fn account_id(mut self, value: impl Into<String>) -> Self {
        self.account_id = Some(value.into());
        self
    }

    pub fn create_experience(mut self, value: bool) -> Self {
        self.create_experience = Some(value);
        self
    }

    pub fn customer_user_id(mut self, value: impl Into<String>) -> Self {
        self.customer_user_id = Some(value.into());
        self
    }

    pub fn external_id(mut self, value: impl Into<String>) -> Self {
        self.external_id = Some(value.into());
        self
    }

    pub fn icon(mut self, value: CreateChannelsRequestIcon) -> Self {
        self.icon = Some(value);
        self
    }

    pub fn kind(mut self, value: CreateChannelsRequestKind) -> Self {
        self.kind = Some(value);
        self
    }

    pub fn name(mut self, value: impl Into<String>) -> Self {
        self.name = Some(value.into());
        self
    }

    pub fn notifications_enabled(mut self, value: bool) -> Self {
        self.notifications_enabled = Some(value);
        self
    }

    pub fn participant_user_ids(mut self, value: Vec<String>) -> Self {
        self.participant_user_ids = Some(value);
        self
    }

    pub fn product_id(mut self, value: impl Into<String>) -> Self {
        self.product_id = Some(value.into());
        self
    }

    pub fn sender_user_id(mut self, value: impl Into<String>) -> Self {
        self.sender_user_id = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`CreateChannelsRequest`].
    /// This method will fail if any of the following fields are not set:
    /// - [`kind`](CreateChannelsRequestBuilder::kind)
    pub fn build(self) -> Result<CreateChannelsRequest, BuildError> {
        Ok(CreateChannelsRequest {
            account_id: self.account_id,
            create_experience: self.create_experience,
            customer_user_id: self.customer_user_id,
            external_id: self.external_id,
            icon: self.icon,
            kind: self.kind.ok_or_else(|| BuildError::missing_field("kind"))?,
            name: self.name,
            notifications_enabled: self.notifications_enabled,
            participant_user_ids: self.participant_user_ids,
            product_id: self.product_id,
            sender_user_id: self.sender_user_id,
        })
    }
}
