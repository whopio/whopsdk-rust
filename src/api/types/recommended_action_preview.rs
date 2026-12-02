pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(tag = "type")]
#[non_exhaustive]
pub enum RecommendedActionPreview {
    #[serde(rename = "checkout_change")]
    #[non_exhaustive]
    CheckoutChange {
        #[serde(default)]
        control: RecommendedActionCheckoutPreviewSide,
        #[serde(default)]
        plan_id: String,
        #[serde(default)]
        treatment: RecommendedActionCheckoutPreviewSide,
    },

    #[serde(rename = "website_ab_test")]
    #[non_exhaustive]
    WebsiteAbTest {
        #[serde(default)]
        app_id: String,
        #[serde(default)]
        base_build_id: String,
        #[serde(default)]
        changed_resources: Vec<RecommendedActionChangedResource>,
        #[serde(default)]
        draft_build_id: String,
        #[serde(default)]
        page_paths: Vec<String>,
        #[serde(default)]
        traffic_percent: i64,
    },

    #[serde(rename = "website_change")]
    #[non_exhaustive]
    WebsiteChange {
        #[serde(default)]
        app_id: String,
        #[serde(skip_serializing_if = "Option::is_none")]
        base_build_id: Option<String>,
        #[serde(default)]
        changed_resources: Vec<RecommendedActionChangedResource>,
        #[serde(default)]
        draft_build_id: String,
        #[serde(default)]
        page_paths: Vec<String>,
    },

    /// Catch-all variant for unrecognized discriminant values.
    /// If the server sends a discriminant not recognized by the current SDK
    /// version, the raw payload is captured here so callers can still inspect it.
    #[serde(untagged)]
    __Unknown(serde_json::Value),
}

impl RecommendedActionPreview {
    pub fn checkout_change(
        control: RecommendedActionCheckoutPreviewSide,
        plan_id: String,
        treatment: RecommendedActionCheckoutPreviewSide,
    ) -> Self {
        Self::CheckoutChange {
            control,
            plan_id,
            treatment,
        }
    }

    pub fn website_ab_test(
        app_id: String,
        base_build_id: String,
        changed_resources: Vec<RecommendedActionChangedResource>,
        draft_build_id: String,
        page_paths: Vec<String>,
        traffic_percent: i64,
    ) -> Self {
        Self::WebsiteAbTest {
            app_id,
            base_build_id,
            changed_resources,
            draft_build_id,
            page_paths,
            traffic_percent,
        }
    }

    pub fn website_change(
        app_id: String,
        changed_resources: Vec<RecommendedActionChangedResource>,
        draft_build_id: String,
        page_paths: Vec<String>,
    ) -> Self {
        Self::WebsiteChange {
            app_id,
            base_build_id: None,
            changed_resources,
            draft_build_id,
            page_paths,
        }
    }

    pub fn website_change_with_base_build_id(
        app_id: String,
        base_build_id: String,
        changed_resources: Vec<RecommendedActionChangedResource>,
        draft_build_id: String,
        page_paths: Vec<String>,
    ) -> Self {
        Self::WebsiteChange {
            app_id,
            base_build_id: Some(base_build_id),
            changed_resources,
            draft_build_id,
            page_paths,
        }
    }

    pub fn unknown(value: serde_json::Value) -> Self {
        Self::__Unknown(value)
    }
}
