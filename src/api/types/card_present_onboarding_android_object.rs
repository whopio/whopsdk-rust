pub use crate::prelude::*;

/// Always `card_present_onboarding`.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum CardPresentOnboardingAndroidObject {
    #[serde(rename = "card_present_onboarding")]
    CardPresentOnboarding,
}
impl fmt::Display for CardPresentOnboardingAndroidObject {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            Self::CardPresentOnboarding => "card_present_onboarding",
        };
        write!(f, "{}", s)
    }
}
