pub use crate::prelude::*;

/// Connects the account's Shopify store with the client ID and secret of an app the merchant created for their own store, so Whop can read its Shopify Payments history. The app needs the `read_shopify_payments_accounts`, `read_shopify_payments_payouts` and `read_shopify_payments_disputes` scopes; `read_orders` is optional and lets Whop leave out disputes on test orders. Requires the `payout:account:update` scope instead of `social_account:create`.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct CreateShopifyExternalAccount {
    /// The account ID, prefixed `biz_`. For an account-scoped API key, omit this field to use its account.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub account_id: Option<String>,
    /// The client ID of the merchant's Shopify app.
    #[serde(default)]
    pub client_id: String,
    /// The client secret of the merchant's Shopify app. Whop checks it with Shopify before connecting and never returns it. Connecting again replaces the saved secret.
    #[serde(default)]
    pub client_secret: String,
    /// The store's URL, admin URL or myshopify.com handle.
    #[serde(default)]
    pub store_url: String,
}

impl CreateShopifyExternalAccount {
    pub fn builder() -> CreateShopifyExternalAccountBuilder {
        <CreateShopifyExternalAccountBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct CreateShopifyExternalAccountBuilder {
    account_id: Option<String>,
    client_id: Option<String>,
    client_secret: Option<String>,
    store_url: Option<String>,
}

impl CreateShopifyExternalAccountBuilder {
    pub fn account_id(mut self, value: impl Into<String>) -> Self {
        self.account_id = Some(value.into());
        self
    }

    pub fn client_id(mut self, value: impl Into<String>) -> Self {
        self.client_id = Some(value.into());
        self
    }

    pub fn client_secret(mut self, value: impl Into<String>) -> Self {
        self.client_secret = Some(value.into());
        self
    }

    pub fn store_url(mut self, value: impl Into<String>) -> Self {
        self.store_url = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`CreateShopifyExternalAccount`].
    /// This method will fail if any of the following fields are not set:
    /// - [`client_id`](CreateShopifyExternalAccountBuilder::client_id)
    /// - [`client_secret`](CreateShopifyExternalAccountBuilder::client_secret)
    /// - [`store_url`](CreateShopifyExternalAccountBuilder::store_url)
    pub fn build(self) -> Result<CreateShopifyExternalAccount, BuildError> {
        Ok(CreateShopifyExternalAccount {
            account_id: self.account_id,
            client_id: self
                .client_id
                .ok_or_else(|| BuildError::missing_field("client_id"))?,
            client_secret: self
                .client_secret
                .ok_or_else(|| BuildError::missing_field("client_secret"))?,
            store_url: self
                .store_url
                .ok_or_else(|| BuildError::missing_field("store_url"))?,
        })
    }
}
