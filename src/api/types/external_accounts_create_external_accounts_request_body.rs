pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(tag = "platform")]
#[non_exhaustive]
pub enum CreateExternalAccountsRequestBody {
    #[serde(rename = "aimerce")]
    #[non_exhaustive]
    Aimerce {
        #[serde(flatten)]
        data: CreateAimerceExternalAccount,
    },

    #[serde(rename = "facebook")]
    #[non_exhaustive]
    Facebook {
        #[serde(flatten)]
        data: CreateFacebookExternalAccount,
    },

    #[serde(rename = "klaviyo")]
    #[non_exhaustive]
    Klaviyo {
        #[serde(flatten)]
        data: CreateKlaviyoExternalAccount,
    },

    #[serde(rename = "shopify")]
    #[non_exhaustive]
    Shopify {
        #[serde(flatten)]
        data: CreateShopifyExternalAccount,
    },

    #[serde(rename = "tiktok")]
    #[non_exhaustive]
    Tiktok {
        #[serde(flatten)]
        data: CreateTiktokExternalAccount,
    },

    /// Catch-all variant for unrecognized discriminant values.
    /// If the server sends a discriminant not recognized by the current SDK
    /// version, the raw payload is captured here so callers can still inspect it.
    #[serde(untagged)]
    __Unknown(serde_json::Value),
}

impl CreateExternalAccountsRequestBody {
    pub fn aimerce(data: CreateAimerceExternalAccount) -> Self {
        Self::Aimerce { data }
    }

    pub fn facebook(data: CreateFacebookExternalAccount) -> Self {
        Self::Facebook { data }
    }

    pub fn klaviyo(data: CreateKlaviyoExternalAccount) -> Self {
        Self::Klaviyo { data }
    }

    pub fn shopify(data: CreateShopifyExternalAccount) -> Self {
        Self::Shopify { data }
    }

    pub fn tiktok(data: CreateTiktokExternalAccount) -> Self {
        Self::Tiktok { data }
    }

    pub fn unknown(value: serde_json::Value) -> Self {
        Self::__Unknown(value)
    }
}
