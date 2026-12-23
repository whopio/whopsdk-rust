pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct CreateSessionCardsResponse {
    /// The ID of the card, prefixed `icrd_`.
    #[serde(default)]
    pub card_id: String,
    /// The cardholder name on the card. It is `null` when the card issuer could not return the name.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name_on_card: Option<String>,
    /// The type of this object. Always `card_session`.
    pub object: CreateSessionCardsResponseObject,
    /// The Basis Theory token that holds the card details.
    #[serde(default)]
    pub session: CreateSessionCardsResponseSession,
}

impl CreateSessionCardsResponse {
    pub fn builder() -> CreateSessionCardsResponseBuilder {
        <CreateSessionCardsResponseBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct CreateSessionCardsResponseBuilder {
    card_id: Option<String>,
    name_on_card: Option<String>,
    object: Option<CreateSessionCardsResponseObject>,
    session: Option<CreateSessionCardsResponseSession>,
}

impl CreateSessionCardsResponseBuilder {
    pub fn card_id(mut self, value: impl Into<String>) -> Self {
        self.card_id = Some(value.into());
        self
    }

    pub fn name_on_card(mut self, value: impl Into<String>) -> Self {
        self.name_on_card = Some(value.into());
        self
    }

    pub fn object(mut self, value: CreateSessionCardsResponseObject) -> Self {
        self.object = Some(value);
        self
    }

    pub fn session(mut self, value: CreateSessionCardsResponseSession) -> Self {
        self.session = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`CreateSessionCardsResponse`].
    /// This method will fail if any of the following fields are not set:
    /// - [`card_id`](CreateSessionCardsResponseBuilder::card_id)
    /// - [`object`](CreateSessionCardsResponseBuilder::object)
    /// - [`session`](CreateSessionCardsResponseBuilder::session)
    pub fn build(self) -> Result<CreateSessionCardsResponse, BuildError> {
        Ok(CreateSessionCardsResponse {
            card_id: self
                .card_id
                .ok_or_else(|| BuildError::missing_field("card_id"))?,
            name_on_card: self.name_on_card,
            object: self
                .object
                .ok_or_else(|| BuildError::missing_field("object"))?,
            session: self
                .session
                .ok_or_else(|| BuildError::missing_field("session"))?,
        })
    }
}
