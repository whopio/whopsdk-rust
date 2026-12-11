pub use crate::prelude::*;

/// What the saved payment method will pay for. Set to `ads_billing` to save a card that pays for Whop Ads on `account_id`. Whop Ads charges the card, so Whop Ads verifies it. This helps reduce security declines on ad payments. `ads_billing` requires `ad_campaign:create` on `account_id`. The buyer always completes a 3D Secure challenge. Omit it for any other payment method.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum CreateSetupIntentsRequestPurpose {
    #[serde(rename = "ads_billing")]
    AdsBilling,
}
impl fmt::Display for CreateSetupIntentsRequestPurpose {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            Self::AdsBilling => "ads_billing",
        };
        write!(f, "{}", s)
    }
}
