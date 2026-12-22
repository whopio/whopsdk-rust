pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(tag = "platform")]
#[non_exhaustive]
pub enum CardPresentOnboarding {
    #[serde(rename = "android")]
    #[non_exhaustive]
    Android {
        #[serde(skip_serializing_if = "Option::is_none")]
        business_country: Option<String>,
        object: CardPresentOnboardingAndroidObject,
        status: CardPresentOnboardingAndroidStatus,
        #[serde(default)]
        supported_countries: Vec<String>,
        #[serde(skip_serializing_if = "Option::is_none")]
        unsupported_reason: Option<CardPresentOnboardingAndroidUnsupportedReason>,
    },

    #[serde(rename = "ios")]
    #[non_exhaustive]
    Ios {
        #[serde(skip_serializing_if = "Option::is_none")]
        business_country: Option<String>,
        object: CardPresentOnboardingIosObject,
        status: CardPresentOnboardingIosStatus,
        #[serde(default)]
        supported_countries: Vec<String>,
        #[serde(skip_serializing_if = "Option::is_none")]
        unsupported_reason: Option<CardPresentOnboardingIosUnsupportedReason>,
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
            business_country: None,
            object,
            status,
            supported_countries,
            unsupported_reason: None,
        }
    }

    pub fn ios(
        object: CardPresentOnboardingIosObject,
        status: CardPresentOnboardingIosStatus,
        supported_countries: Vec<String>,
    ) -> Self {
        Self::Ios {
            business_country: None,
            object,
            status,
            supported_countries,
            unsupported_reason: None,
        }
    }

    pub fn android_with_business_country(
        business_country: String,
        object: CardPresentOnboardingAndroidObject,
        status: CardPresentOnboardingAndroidStatus,
        supported_countries: Vec<String>,
        unsupported_reason: Option<CardPresentOnboardingAndroidUnsupportedReason>,
    ) -> Self {
        Self::Android {
            business_country: Some(business_country),
            object,
            status,
            supported_countries,
            unsupported_reason,
        }
    }

    pub fn android_with_unsupported_reason(
        business_country: Option<String>,
        object: CardPresentOnboardingAndroidObject,
        status: CardPresentOnboardingAndroidStatus,
        supported_countries: Vec<String>,
        unsupported_reason: CardPresentOnboardingAndroidUnsupportedReason,
    ) -> Self {
        Self::Android {
            business_country,
            object,
            status,
            supported_countries,
            unsupported_reason: Some(unsupported_reason),
        }
    }

    pub fn ios_with_business_country(
        business_country: String,
        object: CardPresentOnboardingIosObject,
        status: CardPresentOnboardingIosStatus,
        supported_countries: Vec<String>,
        unsupported_reason: Option<CardPresentOnboardingIosUnsupportedReason>,
    ) -> Self {
        Self::Ios {
            business_country: Some(business_country),
            object,
            status,
            supported_countries,
            unsupported_reason,
        }
    }

    pub fn ios_with_unsupported_reason(
        business_country: Option<String>,
        object: CardPresentOnboardingIosObject,
        status: CardPresentOnboardingIosStatus,
        supported_countries: Vec<String>,
        unsupported_reason: CardPresentOnboardingIosUnsupportedReason,
    ) -> Self {
        Self::Ios {
            business_country,
            object,
            status,
            supported_countries,
            unsupported_reason: Some(unsupported_reason),
        }
    }

    pub fn unknown(value: serde_json::Value) -> Self {
        Self::__Unknown(value)
    }
}
