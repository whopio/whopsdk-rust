pub use crate::prelude::*;

/// Mail `content` to the customer as a handwritten card. The customer does not see it in the chat. Works only in a support chat, with up to 500 characters and no emoji. The text can't be edited later. The account pays $3 with its `handwritten_cards_payment_method` preference, and gets a refund if the card can't be mailed. Requires `payment:manage`.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct CreateMessagesRequestExternalMessage {
    /// The design for the front of the card: a product ID from `GET /products?account_id=biz_bCrnmdXBrGX4vB`, prefixed `prod_`.
    #[serde(default)]
    pub design_id: String,
    /// The address to mail the card to, from `GET /mailing_addresses?member_id=`, prefixed `ma_`.
    #[serde(default)]
    pub mailing_address_id: String,
    /// Always `handwritten_card`.
    pub object: CreateMessagesRequestExternalMessageObject,
}

impl CreateMessagesRequestExternalMessage {
    pub fn builder() -> CreateMessagesRequestExternalMessageBuilder {
        <CreateMessagesRequestExternalMessageBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct CreateMessagesRequestExternalMessageBuilder {
    design_id: Option<String>,
    mailing_address_id: Option<String>,
    object: Option<CreateMessagesRequestExternalMessageObject>,
}

impl CreateMessagesRequestExternalMessageBuilder {
    pub fn design_id(mut self, value: impl Into<String>) -> Self {
        self.design_id = Some(value.into());
        self
    }

    pub fn mailing_address_id(mut self, value: impl Into<String>) -> Self {
        self.mailing_address_id = Some(value.into());
        self
    }

    pub fn object(mut self, value: CreateMessagesRequestExternalMessageObject) -> Self {
        self.object = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`CreateMessagesRequestExternalMessage`].
    /// This method will fail if any of the following fields are not set:
    /// - [`design_id`](CreateMessagesRequestExternalMessageBuilder::design_id)
    /// - [`mailing_address_id`](CreateMessagesRequestExternalMessageBuilder::mailing_address_id)
    /// - [`object`](CreateMessagesRequestExternalMessageBuilder::object)
    pub fn build(self) -> Result<CreateMessagesRequestExternalMessage, BuildError> {
        Ok(CreateMessagesRequestExternalMessage {
            design_id: self
                .design_id
                .ok_or_else(|| BuildError::missing_field("design_id"))?,
            mailing_address_id: self
                .mailing_address_id
                .ok_or_else(|| BuildError::missing_field("mailing_address_id"))?,
            object: self
                .object
                .ok_or_else(|| BuildError::missing_field("object"))?,
        })
    }
}
