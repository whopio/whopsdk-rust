pub use crate::prelude::*;

/// Connects or disconnects the Triple Whale integration, or changes the shop it reports to. Requires the `ad_campaign:create` scope on your API key. Connecting requires a `shop_domain` to report spend against.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct UpdatePreferencesRequestAdsTripleWhaleIntegration {
    /// A Triple Whale Data-In API key with the `Ads: Write` scope, validated against Triple Whale before it is stored. Pass `null` to disconnect. Required unless you are only changing `shop_domain` on an already connected integration, in which case the stored key is reused.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub api_key: Option<String>,
    /// The exact shop domain in Triple Whale's Settings → Store. For Shopify, this is the `.myshopify.com` domain. For a custom sales platform, it is the domain Triple Whale assigned when the shop was set up. Whop strips a leading `https://` and a trailing `/`. What remains must be a bare hostname with no path or spaces. Whop validates it against Triple Whale before storing it, and the API key must have access to it. Omit to keep the stored domain. You can't clear a stored value, only overwrite it with a new domain.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub shop_domain: Option<String>,
}

impl UpdatePreferencesRequestAdsTripleWhaleIntegration {
    pub fn builder() -> UpdatePreferencesRequestAdsTripleWhaleIntegrationBuilder {
        <UpdatePreferencesRequestAdsTripleWhaleIntegrationBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct UpdatePreferencesRequestAdsTripleWhaleIntegrationBuilder {
    api_key: Option<String>,
    shop_domain: Option<String>,
}

impl UpdatePreferencesRequestAdsTripleWhaleIntegrationBuilder {
    pub fn api_key(mut self, value: impl Into<String>) -> Self {
        self.api_key = Some(value.into());
        self
    }

    pub fn shop_domain(mut self, value: impl Into<String>) -> Self {
        self.shop_domain = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`UpdatePreferencesRequestAdsTripleWhaleIntegration`].
    pub fn build(self) -> Result<UpdatePreferencesRequestAdsTripleWhaleIntegration, BuildError> {
        Ok(UpdatePreferencesRequestAdsTripleWhaleIntegration {
            api_key: self.api_key,
            shop_domain: self.shop_domain,
        })
    }
}
