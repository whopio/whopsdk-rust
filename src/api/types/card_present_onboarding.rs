pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(tag = "platform")]
#[non_exhaustive]
pub enum CardPresentOnboarding {
    #[serde(rename = "android")]
    #[non_exhaustive]
    Android {
        object: CardPresentOnboardingAndroidObject,
        status: CardPresentOnboardingAndroidStatus,
        #[serde(default)]
        supported_countries: Vec<String>,
    },

    #[serde(rename = "ios")]
    #[non_exhaustive]
    Ios {
        object: CardPresentOnboardingIosObject,
        status: CardPresentOnboardingIosStatus,
        #[serde(default)]
        supported_countries: Vec<String>,
    },

    /// Catch-all variant for unrecognized discriminant values.
    /// If the server sends a discriminant not recognized by the current SDK
    /// version, the raw payload is captured here so callers can still inspect it.
    #[serde(untagged)]
    __Unknown(serde_json::Value),
}

impl CardPresentOnboarding {
    pub fn android(
        object: CardPresentOnboardingAndroidObject,
        status: CardPresentOnboardingAndroidStatus,
        supported_countries: Vec<String>,
    ) -> Self {
        Self::Android {
            object,
            status,
            supported_countries,
        }
    }

    pub fn ios(
        object: CardPresentOnboardingIosObject,
        status: CardPresentOnboardingIosStatus,
        supported_countries: Vec<String>,
    ) -> Self {
        Self::Ios {
            object,
            status,
            supported_countries,
        }
    }

    pub fn unknown(value: serde_json::Value) -> Self {
        Self::__Unknown(value)
    }
}
