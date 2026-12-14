pub use crate::prelude::*;

/// The platform to connect the external account on. Use `tiktok` to connect the authenticated user’s TikTok profile, `linkedin` for their LinkedIn profile, `youtube` for their YouTube channel, or `x` for their X profile. Use `stripe` to let Whop read the past payments of the account’s Stripe account: pass `account_id`, and the user installs Whop’s app in Stripe. Use `square` to let Whop read the past payments of the account’s Square account: pass `account_id`, and the user approves Whop’s app in Square. Use `paypal` to let Whop read the history of the account’s PayPal business account: pass `account_id`, and the user approves Whop in PayPal. A `paypal` connection needs a user credential. `stripe`, `square` and `paypal` require the `payout:account:update` scope instead of `social_account:create`. Use `slack` to connect the authenticated user's Slack account to the account: pass `account_id`.
#[non_exhaustive]
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum ConnectExternalAccountsRequestPlatform {
    Tiktok,
    Linkedin,
    Youtube,
    X,
    Quickbooks,
    Stripe,
    Square,
    Paypal,
    Slack,
    /// This variant is used for forward compatibility.
    /// If the server sends a value not recognized by the current SDK version,
    /// it will be captured here with the raw string value.
    __Unknown(String),
}
impl Serialize for ConnectExternalAccountsRequestPlatform {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self {
            Self::Tiktok => serializer.serialize_str("tiktok"),
            Self::Linkedin => serializer.serialize_str("linkedin"),
            Self::Youtube => serializer.serialize_str("youtube"),
            Self::X => serializer.serialize_str("x"),
            Self::Quickbooks => serializer.serialize_str("quickbooks"),
            Self::Stripe => serializer.serialize_str("stripe"),
            Self::Square => serializer.serialize_str("square"),
            Self::Paypal => serializer.serialize_str("paypal"),
            Self::Slack => serializer.serialize_str("slack"),
            Self::__Unknown(val) => serializer.serialize_str(val),
        }
    }
}

impl<'de> Deserialize<'de> for ConnectExternalAccountsRequestPlatform {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let value = String::deserialize(deserializer)?;
        match value.as_str() {
            "tiktok" => Ok(Self::Tiktok),
            "linkedin" => Ok(Self::Linkedin),
            "youtube" => Ok(Self::Youtube),
            "x" => Ok(Self::X),
            "quickbooks" => Ok(Self::Quickbooks),
            "stripe" => Ok(Self::Stripe),
            "square" => Ok(Self::Square),
            "paypal" => Ok(Self::Paypal),
            "slack" => Ok(Self::Slack),
            _ => Ok(Self::__Unknown(value)),
        }
    }
}

impl fmt::Display for ConnectExternalAccountsRequestPlatform {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Tiktok => write!(f, "tiktok"),
            Self::Linkedin => write!(f, "linkedin"),
            Self::Youtube => write!(f, "youtube"),
            Self::X => write!(f, "x"),
            Self::Quickbooks => write!(f, "quickbooks"),
            Self::Stripe => write!(f, "stripe"),
            Self::Square => write!(f, "square"),
            Self::Paypal => write!(f, "paypal"),
            Self::Slack => write!(f, "slack"),
            Self::__Unknown(val) => write!(f, "{}", val),
        }
    }
}
