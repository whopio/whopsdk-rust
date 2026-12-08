pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct CreateCardsResponse {
    /// The billing address.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub billing: Option<CreateCardsResponseBilling>,
    /// When the card was canceled.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    #[serde(with = "crate::core::flexible_datetime::offset::option")]
    pub canceled_at: Option<DateTime<FixedOffset>>,
    /// When the card was created.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    #[serde(with = "crate::core::flexible_datetime::offset::option")]
    pub created_at: Option<DateTime<FixedOffset>>,
    /// The digital wallets the card has been added to. List Cards, Update Card, and webhook payloads return `null`, as does Retrieve Card when the wallets cannot be retrieved.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub digital_wallets: Option<Vec<CreateCardsResponseDigitalWalletsItem>>,
    /// Card expiration month.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub expiration_month: Option<String>,
    /// Card expiration year.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub expiration_year: Option<String>,
    /// Card ID, prefixed `icrd_`.
    #[serde(default)]
    pub id: String,
    /// `true` once the issuer has issued the card. `false` for an invited card still waiting on its cardholder's onboarding or review, or one the issuer declined; it has no card number until it is issued.
    #[serde(default)]
    pub issued: bool,
    /// Last four digits of the card number. `null` for pending invitation cards.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub last4: Option<String>,
    /// The spending limit configuration.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub limit: Option<CreateCardsResponseLimit>,
    /// Card display name.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    pub object: CreateCardsResponseObject,
    /// Sensitive card details. Present only on `GET /cards/:id` for active cards; `null` when the card is inactive or details cannot be retrieved.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub secrets: Option<CreateCardsResponseSecrets>,
    /// Total spend in the last 30 days, in cents.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub spent_last_month: Option<i64>,
    /// The card status. `frozen` cards decline every purchase until unfrozen. `invited`, `pending` and `manual_review` mean the card is waiting for the cardholder to finish onboarding or review. `denied` means the issuer declined the cardholder, so the card will never be issued.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub status: Option<CreateCardsResponseStatus>,
    /// The card type.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub r#type: Option<CreateCardsResponseType>,
    /// Cardholder user ID, prefixed `user_`, when assigned.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub user_id: Option<String>,
}

impl CreateCardsResponse {
    pub fn builder() -> CreateCardsResponseBuilder {
        <CreateCardsResponseBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct CreateCardsResponseBuilder {
    billing: Option<CreateCardsResponseBilling>,
    canceled_at: Option<DateTime<FixedOffset>>,
    created_at: Option<DateTime<FixedOffset>>,
    digital_wallets: Option<Vec<CreateCardsResponseDigitalWalletsItem>>,
    expiration_month: Option<String>,
    expiration_year: Option<String>,
    id: Option<String>,
    issued: Option<bool>,
    last4: Option<String>,
    limit: Option<CreateCardsResponseLimit>,
    name: Option<String>,
    object: Option<CreateCardsResponseObject>,
    secrets: Option<CreateCardsResponseSecrets>,
    spent_last_month: Option<i64>,
    status: Option<CreateCardsResponseStatus>,
    r#type: Option<CreateCardsResponseType>,
    user_id: Option<String>,
}

impl CreateCardsResponseBuilder {
    pub fn billing(mut self, value: CreateCardsResponseBilling) -> Self {
        self.billing = Some(value);
        self
    }

    pub fn canceled_at(mut self, value: DateTime<FixedOffset>) -> Self {
        self.canceled_at = Some(value);
        self
    }

    pub fn created_at(mut self, value: DateTime<FixedOffset>) -> Self {
        self.created_at = Some(value);
        self
    }

    pub fn digital_wallets(mut self, value: Vec<CreateCardsResponseDigitalWalletsItem>) -> Self {
        self.digital_wallets = Some(value);
        self
    }

    pub fn expiration_month(mut self, value: impl Into<String>) -> Self {
        self.expiration_month = Some(value.into());
        self
    }

    pub fn expiration_year(mut self, value: impl Into<String>) -> Self {
        self.expiration_year = Some(value.into());
        self
    }

    pub fn id(mut self, value: impl Into<String>) -> Self {
        self.id = Some(value.into());
        self
    }

    pub fn issued(mut self, value: bool) -> Self {
        self.issued = Some(value);
        self
    }

    pub fn last4(mut self, value: impl Into<String>) -> Self {
        self.last4 = Some(value.into());
        self
    }

    pub fn limit(mut self, value: CreateCardsResponseLimit) -> Self {
        self.limit = Some(value);
        self
    }

    pub fn name(mut self, value: impl Into<String>) -> Self {
        self.name = Some(value.into());
        self
    }

    pub fn object(mut self, value: CreateCardsResponseObject) -> Self {
        self.object = Some(value);
        self
    }

    pub fn secrets(mut self, value: CreateCardsResponseSecrets) -> Self {
        self.secrets = Some(value);
        self
    }

    pub fn spent_last_month(mut self, value: i64) -> Self {
        self.spent_last_month = Some(value);
        self
    }

    pub fn status(mut self, value: CreateCardsResponseStatus) -> Self {
        self.status = Some(value);
        self
    }

    pub fn r#type(mut self, value: CreateCardsResponseType) -> Self {
        self.r#type = Some(value);
        self
    }

    pub fn user_id(mut self, value: impl Into<String>) -> Self {
        self.user_id = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`CreateCardsResponse`].
    /// This method will fail if any of the following fields are not set:
    /// - [`id`](CreateCardsResponseBuilder::id)
    /// - [`issued`](CreateCardsResponseBuilder::issued)
    /// - [`object`](CreateCardsResponseBuilder::object)
    pub fn build(self) -> Result<CreateCardsResponse, BuildError> {
        Ok(CreateCardsResponse {
            billing: self.billing,
            canceled_at: self.canceled_at,
            created_at: self.created_at,
            digital_wallets: self.digital_wallets,
            expiration_month: self.expiration_month,
            expiration_year: self.expiration_year,
            id: self.id.ok_or_else(|| BuildError::missing_field("id"))?,
            issued: self
                .issued
                .ok_or_else(|| BuildError::missing_field("issued"))?,
            last4: self.last4,
            limit: self.limit,
            name: self.name,
            object: self
                .object
                .ok_or_else(|| BuildError::missing_field("object"))?,
            secrets: self.secrets,
            spent_last_month: self.spent_last_month,
            status: self.status,
            r#type: self.r#type,
            user_id: self.user_id,
        })
    }
}
