pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
#[serde(untagged)]
pub enum RecommendedActionPreview {
    RecommendedActionWebsitePreview(RecommendedActionWebsitePreview),

    RecommendedActionCheckoutChangePreview(RecommendedActionCheckoutChangePreview),

    RecommendedActionEmailPreview(RecommendedActionEmailPreview),

    RecommendedActionBlastPreview(RecommendedActionBlastPreview),

    RecommendedActionAdVideoPreview(RecommendedActionAdVideoPreview),

    RecommendedActionAdImagePreview(RecommendedActionAdImagePreview),

    RecommendedActionAutomationPreview(RecommendedActionAutomationPreview),

    RecommendedActionAdConversionEventPreview(RecommendedActionAdConversionEventPreview),
}

impl RecommendedActionPreview {
    pub fn is_recommended_action_website_preview(&self) -> bool {
        matches!(self, Self::RecommendedActionWebsitePreview(_))
    }

    pub fn is_recommended_action_checkout_change_preview(&self) -> bool {
        matches!(self, Self::RecommendedActionCheckoutChangePreview(_))
    }

    pub fn is_recommended_action_email_preview(&self) -> bool {
        matches!(self, Self::RecommendedActionEmailPreview(_))
    }

    pub fn is_recommended_action_blast_preview(&self) -> bool {
        matches!(self, Self::RecommendedActionBlastPreview(_))
    }

    pub fn is_recommended_action_ad_video_preview(&self) -> bool {
        matches!(self, Self::RecommendedActionAdVideoPreview(_))
    }

    pub fn is_recommended_action_ad_image_preview(&self) -> bool {
        matches!(self, Self::RecommendedActionAdImagePreview(_))
    }

    pub fn is_recommended_action_automation_preview(&self) -> bool {
        matches!(self, Self::RecommendedActionAutomationPreview(_))
    }

    pub fn is_recommended_action_ad_conversion_event_preview(&self) -> bool {
        matches!(self, Self::RecommendedActionAdConversionEventPreview(_))
    }

    pub fn as_recommended_action_website_preview(
        &self,
    ) -> Option<&RecommendedActionWebsitePreview> {
        match self {
            Self::RecommendedActionWebsitePreview(value) => Some(value),
            _ => None,
        }
    }

    pub fn into_recommended_action_website_preview(
        self,
    ) -> Option<RecommendedActionWebsitePreview> {
        match self {
            Self::RecommendedActionWebsitePreview(value) => Some(value),
            _ => None,
        }
    }

    pub fn as_recommended_action_checkout_change_preview(
        &self,
    ) -> Option<&RecommendedActionCheckoutChangePreview> {
        match self {
            Self::RecommendedActionCheckoutChangePreview(value) => Some(value),
            _ => None,
        }
    }

    pub fn into_recommended_action_checkout_change_preview(
        self,
    ) -> Option<RecommendedActionCheckoutChangePreview> {
        match self {
            Self::RecommendedActionCheckoutChangePreview(value) => Some(value),
            _ => None,
        }
    }

    pub fn as_recommended_action_email_preview(&self) -> Option<&RecommendedActionEmailPreview> {
        match self {
            Self::RecommendedActionEmailPreview(value) => Some(value),
            _ => None,
        }
    }

    pub fn into_recommended_action_email_preview(self) -> Option<RecommendedActionEmailPreview> {
        match self {
            Self::RecommendedActionEmailPreview(value) => Some(value),
            _ => None,
        }
    }

    pub fn as_recommended_action_blast_preview(&self) -> Option<&RecommendedActionBlastPreview> {
        match self {
            Self::RecommendedActionBlastPreview(value) => Some(value),
            _ => None,
        }
    }

    pub fn into_recommended_action_blast_preview(self) -> Option<RecommendedActionBlastPreview> {
        match self {
            Self::RecommendedActionBlastPreview(value) => Some(value),
            _ => None,
        }
    }

    pub fn as_recommended_action_ad_video_preview(
        &self,
    ) -> Option<&RecommendedActionAdVideoPreview> {
        match self {
            Self::RecommendedActionAdVideoPreview(value) => Some(value),
            _ => None,
        }
    }

    pub fn into_recommended_action_ad_video_preview(
        self,
    ) -> Option<RecommendedActionAdVideoPreview> {
        match self {
            Self::RecommendedActionAdVideoPreview(value) => Some(value),
            _ => None,
        }
    }

    pub fn as_recommended_action_ad_image_preview(
        &self,
    ) -> Option<&RecommendedActionAdImagePreview> {
        match self {
            Self::RecommendedActionAdImagePreview(value) => Some(value),
            _ => None,
        }
    }

    pub fn into_recommended_action_ad_image_preview(
        self,
    ) -> Option<RecommendedActionAdImagePreview> {
        match self {
            Self::RecommendedActionAdImagePreview(value) => Some(value),
            _ => None,
        }
    }

    pub fn as_recommended_action_automation_preview(
        &self,
    ) -> Option<&RecommendedActionAutomationPreview> {
        match self {
            Self::RecommendedActionAutomationPreview(value) => Some(value),
            _ => None,
        }
    }

    pub fn into_recommended_action_automation_preview(
        self,
    ) -> Option<RecommendedActionAutomationPreview> {
        match self {
            Self::RecommendedActionAutomationPreview(value) => Some(value),
            _ => None,
        }
    }

    pub fn as_recommended_action_ad_conversion_event_preview(
        &self,
    ) -> Option<&RecommendedActionAdConversionEventPreview> {
        match self {
            Self::RecommendedActionAdConversionEventPreview(value) => Some(value),
            _ => None,
        }
    }

    pub fn into_recommended_action_ad_conversion_event_preview(
        self,
    ) -> Option<RecommendedActionAdConversionEventPreview> {
        match self {
            Self::RecommendedActionAdConversionEventPreview(value) => Some(value),
            _ => None,
        }
    }
}

impl fmt::Display for RecommendedActionPreview {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::RecommendedActionWebsitePreview(value) => write!(
                f,
                "{}",
                serde_json::to_string(value).unwrap_or_else(|_| format!("{:?}", value))
            ),
            Self::RecommendedActionCheckoutChangePreview(value) => write!(
                f,
                "{}",
                serde_json::to_string(value).unwrap_or_else(|_| format!("{:?}", value))
            ),
            Self::RecommendedActionEmailPreview(value) => write!(
                f,
                "{}",
                serde_json::to_string(value).unwrap_or_else(|_| format!("{:?}", value))
            ),
            Self::RecommendedActionBlastPreview(value) => write!(
                f,
                "{}",
                serde_json::to_string(value).unwrap_or_else(|_| format!("{:?}", value))
            ),
            Self::RecommendedActionAdVideoPreview(value) => write!(
                f,
                "{}",
                serde_json::to_string(value).unwrap_or_else(|_| format!("{:?}", value))
            ),
            Self::RecommendedActionAdImagePreview(value) => write!(
                f,
                "{}",
                serde_json::to_string(value).unwrap_or_else(|_| format!("{:?}", value))
            ),
            Self::RecommendedActionAutomationPreview(value) => write!(
                f,
                "{}",
                serde_json::to_string(value).unwrap_or_else(|_| format!("{:?}", value))
            ),
            Self::RecommendedActionAdConversionEventPreview(value) => write!(
                f,
                "{}",
                serde_json::to_string(value).unwrap_or_else(|_| format!("{:?}", value))
            ),
        }
    }
}
