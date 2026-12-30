pub use crate::prelude::*;

/// How the account pays for handwritten cards, replaced as a whole.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct UpdatePreferencesRequestHandwrittenCardsPaymentMethod {
    /// The signed-in user's saved card, from `GET /payment_methods`, prefixed `payt_`. Required for `card`. Leave it out for the account's balance.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<String>,
    /// The funding source kind.
    pub r#type: UpdatePreferencesRequestHandwrittenCardsPaymentMethodType,
}

impl UpdatePreferencesRequestHandwrittenCardsPaymentMethod {
    pub fn builder() -> UpdatePreferencesRequestHandwrittenCardsPaymentMethodBuilder {
        <UpdatePreferencesRequestHandwrittenCardsPaymentMethodBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct UpdatePreferencesRequestHandwrittenCardsPaymentMethodBuilder {
    id: Option<String>,
    r#type: Option<UpdatePreferencesRequestHandwrittenCardsPaymentMethodType>,
}

impl UpdatePreferencesRequestHandwrittenCardsPaymentMethodBuilder {
    pub fn id(mut self, value: impl Into<String>) -> Self {
        self.id = Some(value.into());
        self
    }

    pub fn r#type(
        mut self,
        value: UpdatePreferencesRequestHandwrittenCardsPaymentMethodType,
    ) -> Self {
        self.r#type = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`UpdatePreferencesRequestHandwrittenCardsPaymentMethod`].
    /// This method will fail if any of the following fields are not set:
    /// - [`r#type`](UpdatePreferencesRequestHandwrittenCardsPaymentMethodBuilder::r#type)
    pub fn build(
        self,
    ) -> Result<UpdatePreferencesRequestHandwrittenCardsPaymentMethod, BuildError> {
        Ok(UpdatePreferencesRequestHandwrittenCardsPaymentMethod {
            id: self.id,
            r#type: self
                .r#type
                .ok_or_else(|| BuildError::missing_field("r#type"))?,
        })
    }
}
