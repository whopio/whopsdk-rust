pub use crate::prelude::*;

/// The platform the parent social account exists on.
#[non_exhaustive]
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum SocialAccountParentPlatform {
    X,
    Instagram,
    Youtube,
    Tiktok,
    Facebook,
    Discord,
    Telegram,
    Linkedin,
    Snapchat,
    Klaviyo,
    Quickbooks,
    Aimerce,
    Stripe,
    Shopify,
    Square,
    Paypal,
    Slack,
    /// This variant is used for forward compatibility.
    /// If the server sends a value not recognized by the current SDK version,
    /// it will be captured here with the raw string value.
    __Unknown(String),
}
impl Serialize for SocialAccountParentPlatform {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self {
            Self::X => serializer.serialize_str("x"),
            Self::Instagram => serializer.serialize_str("instagram"),
            Self::Youtube => serializer.serialize_str("youtube"),
            Self::Tiktok => serializer.serialize_str("tiktok"),
            Self::Facebook => serializer.serialize_str("facebook"),
            Self::Discord => serializer.serialize_str("discord"),
            Self::Telegram => serializer.serialize_str("telegram"),
            Self::Linkedin => serializer.serialize_str("linkedin"),
            Self::Snapchat => serializer.serialize_str("snapchat"),
            Self::Klaviyo => serializer.serialize_str("klaviyo"),
            Self::Quickbooks => serializer.serialize_str("quickbooks"),
            Self::Aimerce => serializer.serialize_str("aimerce"),
            Self::Stripe => serializer.serialize_str("stripe"),
            Self::Shopify => serializer.serialize_str("shopify"),
            Self::Square => serializer.serialize_str("square"),
            Self::Paypal => serializer.serialize_str("paypal"),
            Self::Slack => serializer.serialize_str("slack"),
            Self::__Unknown(val) => serializer.serialize_str(val),
        }
    }
}

impl<'de> Deserialize<'de> for SocialAccountParentPlatform {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let value = String::deserialize(deserializer)?;
        match value.as_str() {
            "x" => Ok(Self::X),
            "instagram" => Ok(Self::Instagram),
            "youtube" => Ok(Self::Youtube),
            "tiktok" => Ok(Self::Tiktok),
            "facebook" => Ok(Self::Facebook),
            "discord" => Ok(Self::Discord),
            "telegram" => Ok(Self::Telegram),
            "linkedin" => Ok(Self::Linkedin),
            "snapchat" => Ok(Self::Snapchat),
            "klaviyo" => Ok(Self::Klaviyo),
            "quickbooks" => Ok(Self::Quickbooks),
            "aimerce" => Ok(Self::Aimerce),
            "stripe" => Ok(Self::Stripe),
            "shopify" => Ok(Self::Shopify),
            "square" => Ok(Self::Square),
            "paypal" => Ok(Self::Paypal),
            "slack" => Ok(Self::Slack),
            _ => Ok(Self::__Unknown(value)),
        }
    }
}

impl fmt::Display for SocialAccountParentPlatform {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::X => write!(f, "x"),
            Self::Instagram => write!(f, "instagram"),
            Self::Youtube => write!(f, "youtube"),
            Self::Tiktok => write!(f, "tiktok"),
            Self::Facebook => write!(f, "facebook"),
            Self::Discord => write!(f, "discord"),
            Self::Telegram => write!(f, "telegram"),
            Self::Linkedin => write!(f, "linkedin"),
            Self::Snapchat => write!(f, "snapchat"),
            Self::Klaviyo => write!(f, "klaviyo"),
            Self::Quickbooks => write!(f, "quickbooks"),
            Self::Aimerce => write!(f, "aimerce"),
            Self::Stripe => write!(f, "stripe"),
            Self::Shopify => write!(f, "shopify"),
            Self::Square => write!(f, "square"),
            Self::Paypal => write!(f, "paypal"),
            Self::Slack => write!(f, "slack"),
            Self::__Unknown(val) => write!(f, "{}", val),
        }
    }
}
