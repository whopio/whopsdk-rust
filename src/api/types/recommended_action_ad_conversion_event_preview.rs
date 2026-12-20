pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct RecommendedActionAdConversionEventPreview {
    /// The ad group the action changes, prefixed `adgrp_`.
    #[serde(default)]
    pub ad_group_id: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub conversion_event: Option<ConversionEvent>,
    #[serde(default)]
    pub funnel: Vec<RecommendedActionAdConversionEventFunnelStep>,
    /// The event the ad group optimizes for now, such as `purchase`.
    #[serde(default)]
    pub previous_conversion_event: String,
}

impl RecommendedActionAdConversionEventPreview {
    pub fn builder() -> RecommendedActionAdConversionEventPreviewBuilder {
        <RecommendedActionAdConversionEventPreviewBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct RecommendedActionAdConversionEventPreviewBuilder {
    ad_group_id: Option<String>,
    conversion_event: Option<ConversionEvent>,
    funnel: Option<Vec<RecommendedActionAdConversionEventFunnelStep>>,
    previous_conversion_event: Option<String>,
}

impl RecommendedActionAdConversionEventPreviewBuilder {
    pub fn ad_group_id(mut self, value: impl Into<String>) -> Self {
        self.ad_group_id = Some(value.into());
        self
    }

    pub fn conversion_event(mut self, value: ConversionEvent) -> Self {
        self.conversion_event = Some(value);
        self
    }

    pub fn funnel(mut self, value: Vec<RecommendedActionAdConversionEventFunnelStep>) -> Self {
        self.funnel = Some(value);
        self
    }

    pub fn previous_conversion_event(mut self, value: impl Into<String>) -> Self {
        self.previous_conversion_event = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`RecommendedActionAdConversionEventPreview`].
    /// This method will fail if any of the following fields are not set:
    /// - [`ad_group_id`](RecommendedActionAdConversionEventPreviewBuilder::ad_group_id)
    /// - [`funnel`](RecommendedActionAdConversionEventPreviewBuilder::funnel)
    /// - [`previous_conversion_event`](RecommendedActionAdConversionEventPreviewBuilder::previous_conversion_event)
    pub fn build(self) -> Result<RecommendedActionAdConversionEventPreview, BuildError> {
        Ok(RecommendedActionAdConversionEventPreview {
            ad_group_id: self
                .ad_group_id
                .ok_or_else(|| BuildError::missing_field("ad_group_id"))?,
            conversion_event: self.conversion_event,
            funnel: self
                .funnel
                .ok_or_else(|| BuildError::missing_field("funnel"))?,
            previous_conversion_event: self
                .previous_conversion_event
                .ok_or_else(|| BuildError::missing_field("previous_conversion_event"))?,
        })
    }
}
