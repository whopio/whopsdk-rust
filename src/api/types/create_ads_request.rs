pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct CreateAdsRequest {
    /// The account to create an inline `ad_group.ad_campaign` under. Defaults to the account-scoped key's own account.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub account_id: Option<String>,
    /// An inline ad group to create (same shape as POST /ad_groups, including ad_campaign_id). Creates the ad group and the ad together. Provide this OR ad_group_id.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ad_group: Option<HashMap<String, serde_json::Value>>,
    /// The existing ad group to create the ad in. Provide this OR ad_group, not both.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ad_group_id: Option<String>,
    /// The call-to-action button shown on the ad.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub call_to_action: Option<CreateAdsRequestCallToAction>,
    /// The ad's creative assets. Each entry is an uploaded file id with an optional format; omit format for the original asset. Entries with no format become a carousel's ordered cards, sharing the ad's copy.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub creatives: Option<Vec<CreateAdsRequestCreativesItem>>,
    /// The description shown on the ad.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub descriptions: Option<Vec<CreateAdsRequestDescriptionsItem>>,
    /// The headline shown on the ad.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub headlines: Option<Vec<CreateAdsRequestHeadlinesItem>>,
    /// An optional link to the live social post. Whop stores it and does not fetch the post. Send an empty string to clear it. The ad still needs its uploaded creative.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub post_url: Option<String>,
    /// The primary text shown in the ad body. Several entries make text variations.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub primary_texts: Option<Vec<CreateAdsRequestPrimaryTextsItem>>,
    /// Files that give context for the ad, such as product photos, brand guidelines, or example ads. Each file is at most 10 MB. Send PNG, JPEG, WebP, or GIF images, MP4 or MOV videos, PDFs, or plain text or markdown files. They are never shown in the ad.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reference_files: Option<Vec<CreateAdsRequestReferenceFilesItem>>,
    /// The display name of the ad.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub title: Option<String>,
    /// The URL the ad links to. Query parameters are merged into url_parameters, so the stored URL is always bare.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub url: Option<String>,
    /// Query parameters to append to the destination URL, keyed by parameter name. Merged with any query string on `url`. Whop adds its own click-attribution parameters; those are reserved, and setting one returns an error that names it.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub url_parameters: Option<HashMap<String, serde_json::Value>>,
}

impl CreateAdsRequest {
    pub fn builder() -> CreateAdsRequestBuilder {
        <CreateAdsRequestBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct CreateAdsRequestBuilder {
    account_id: Option<String>,
    ad_group: Option<HashMap<String, serde_json::Value>>,
    ad_group_id: Option<String>,
    call_to_action: Option<CreateAdsRequestCallToAction>,
    creatives: Option<Vec<CreateAdsRequestCreativesItem>>,
    descriptions: Option<Vec<CreateAdsRequestDescriptionsItem>>,
    headlines: Option<Vec<CreateAdsRequestHeadlinesItem>>,
    post_url: Option<String>,
    primary_texts: Option<Vec<CreateAdsRequestPrimaryTextsItem>>,
    reference_files: Option<Vec<CreateAdsRequestReferenceFilesItem>>,
    title: Option<String>,
    url: Option<String>,
    url_parameters: Option<HashMap<String, serde_json::Value>>,
}

impl CreateAdsRequestBuilder {
    pub fn account_id(mut self, value: impl Into<String>) -> Self {
        self.account_id = Some(value.into());
        self
    }

    pub fn ad_group(mut self, value: HashMap<String, serde_json::Value>) -> Self {
        self.ad_group = Some(value);
        self
    }

    pub fn ad_group_id(mut self, value: impl Into<String>) -> Self {
        self.ad_group_id = Some(value.into());
        self
    }

    pub fn call_to_action(mut self, value: CreateAdsRequestCallToAction) -> Self {
        self.call_to_action = Some(value);
        self
    }

    pub fn creatives(mut self, value: Vec<CreateAdsRequestCreativesItem>) -> Self {
        self.creatives = Some(value);
        self
    }

    pub fn descriptions(mut self, value: Vec<CreateAdsRequestDescriptionsItem>) -> Self {
        self.descriptions = Some(value);
        self
    }

    pub fn headlines(mut self, value: Vec<CreateAdsRequestHeadlinesItem>) -> Self {
        self.headlines = Some(value);
        self
    }

    pub fn post_url(mut self, value: impl Into<String>) -> Self {
        self.post_url = Some(value.into());
        self
    }

    pub fn primary_texts(mut self, value: Vec<CreateAdsRequestPrimaryTextsItem>) -> Self {
        self.primary_texts = Some(value);
        self
    }

    pub fn reference_files(mut self, value: Vec<CreateAdsRequestReferenceFilesItem>) -> Self {
        self.reference_files = Some(value);
        self
    }

    pub fn title(mut self, value: impl Into<String>) -> Self {
        self.title = Some(value.into());
        self
    }

    pub fn url(mut self, value: impl Into<String>) -> Self {
        self.url = Some(value.into());
        self
    }

    pub fn url_parameters(mut self, value: HashMap<String, serde_json::Value>) -> Self {
        self.url_parameters = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`CreateAdsRequest`].
    pub fn build(self) -> Result<CreateAdsRequest, BuildError> {
        Ok(CreateAdsRequest {
            account_id: self.account_id,
            ad_group: self.ad_group,
            ad_group_id: self.ad_group_id,
            call_to_action: self.call_to_action,
            creatives: self.creatives,
            descriptions: self.descriptions,
            headlines: self.headlines,
            post_url: self.post_url,
            primary_texts: self.primary_texts,
            reference_files: self.reference_files,
            title: self.title,
            url: self.url,
            url_parameters: self.url_parameters,
        })
    }
}
