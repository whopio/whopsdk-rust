pub use crate::prelude::*;

/// Set it to `account` to make the account the merchant of record. Only some business categories can switch. A subaccount can also switch when Whop has approved its platform. Its business category must not be prohibited. The business must be verified and registered in the United States. The switch cannot be undone. The response shows `pending` until approval. Checkout takes no payments until then. After the switch, the account accepts only card, Apple Pay, Google Pay, crypto and bank wire payments. The account is the merchant of record for card, Apple Pay and Google Pay payments. Whop stays the merchant of record for crypto and bank wire payments. PayPal, buy now pay later and local payment methods stop. Requires the `payout:account:update` scope on your API key.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum UpdatePreferencesRequestMerchantOfRecord {
    #[serde(rename = "account")]
    Account,
}
impl fmt::Display for UpdatePreferencesRequestMerchantOfRecord {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            Self::Account => "account",
        };
        write!(f, "{}", s)
    }
}
