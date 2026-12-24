pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct RecommendedActionWebsitePreview {
    /// App ID of the website, prefixed `app_`.
    #[serde(default)]
    pub app_id: String,
    /// Name of the arm the drafted build shows its change under. `null` when the change shows to every visitor.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub arm: Option<String>,
    /// App build ID of the live build the draft was made from, prefixed `apbu_`. `null` when the website has no live build.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub base_build_id: Option<String>,
    #[serde(default)]
    pub changed_resources: Vec<RecommendedActionChangedResource>,
    /// App build ID of the drafted build, prefixed `apbu_`.
    #[serde(default)]
    pub draft_build_id: String,
    /// Flag key of the experiment the drafted build gates its change on. `null` when the change shows to every visitor.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub flag_key: Option<String>,
    #[serde(default)]
    pub page_paths: Vec<String>,
    #[serde(default)]
    pub seo_changes: Vec<RecommendedActionSeoChange>,
    /// Percentage of visitors who see the drafted build during the test, such as `50`. `null` when running the action publishes the drafted build to every visitor.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub traffic_percent: Option<i64>,
}

impl RecommendedActionWebsitePreview {
    pub fn builder() -> RecommendedActionWebsitePreviewBuilder {
        <RecommendedActionWebsitePreviewBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct RecommendedActionWebsitePreviewBuilder {
    app_id: Option<String>,
    arm: Option<String>,
    base_build_id: Option<String>,
    changed_resources: Option<Vec<RecommendedActionChangedResource>>,
    draft_build_id: Option<String>,
    flag_key: Option<String>,
    page_paths: Option<Vec<String>>,
    seo_changes: Option<Vec<RecommendedActionSeoChange>>,
    traffic_percent: Option<i64>,
}

impl RecommendedActionWebsitePreviewBuilder {
    pub fn app_id(mut self, value: impl Into<String>) -> Self {
        self.app_id = Some(value.into());
        self
    }

    pub fn arm(mut self, value: impl Into<String>) -> Self {
        self.arm = Some(value.into());
        self
    }

    pub fn base_build_id(mut self, value: impl Into<String>) -> Self {
        self.base_build_id = Some(value.into());
        self
    }

    pub fn changed_resources(mut self, value: Vec<RecommendedActionChangedResource>) -> Self {
        self.changed_resources = Some(value);
        self
    }

    pub fn draft_build_id(mut self, value: impl Into<String>) -> Self {
        self.draft_build_id = Some(value.into());
        self
    }

    pub fn flag_key(mut self, value: impl Into<String>) -> Self {
        self.flag_key = Some(value.into());
        self
    }

    pub fn page_paths(mut self, value: Vec<String>) -> Self {
        self.page_paths = Some(value);
        self
    }

    pub fn seo_changes(mut self, value: Vec<RecommendedActionSeoChange>) -> Self {
        self.seo_changes = Some(value);
        self
    }

    pub fn traffic_percent(mut self, value: i64) -> Self {
        self.traffic_percent = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`RecommendedActionWebsitePreview`].
    /// This method will fail if any of the following fields are not set:
    /// - [`app_id`](RecommendedActionWebsitePreviewBuilder::app_id)
    /// - [`changed_resources`](RecommendedActionWebsitePreviewBuilder::changed_resources)
    /// - [`draft_build_id`](RecommendedActionWebsitePreviewBuilder::draft_build_id)
    /// - [`page_paths`](RecommendedActionWebsitePreviewBuilder::page_paths)
    /// - [`seo_changes`](RecommendedActionWebsitePreviewBuilder::seo_changes)
    pub fn build(self) -> Result<RecommendedActionWebsitePreview, BuildError> {
        Ok(RecommendedActionWebsitePreview {
            app_id: self
                .app_id
                .ok_or_else(|| BuildError::missing_field("app_id"))?,
            arm: self.arm,
            base_build_id: self.base_build_id,
            changed_resources: self
                .changed_resources
                .ok_or_else(|| BuildError::missing_field("changed_resources"))?,
            draft_build_id: self
                .draft_build_id
                .ok_or_else(|| BuildError::missing_field("draft_build_id"))?,
            flag_key: self.flag_key,
            page_paths: self
                .page_paths
                .ok_or_else(|| BuildError::missing_field("page_paths"))?,
            seo_changes: self
                .seo_changes
                .ok_or_else(|| BuildError::missing_field("seo_changes"))?,
            traffic_percent: self.traffic_percent,
        })
    }
}
