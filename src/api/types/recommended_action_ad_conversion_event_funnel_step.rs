pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct RecommendedActionAdConversionEventFunnelStep {
    /// How many of this event the ad group's campaign brought in the window the action was written from.
    #[serde(default)]
    pub count: i64,
    /// The event, by the name the ad group optimizes for, such as `purchase`, `complete_registration` or a custom pixel event's name.
    #[serde(default)]
    pub event: String,
}

impl RecommendedActionAdConversionEventFunnelStep {
    pub fn builder() -> RecommendedActionAdConversionEventFunnelStepBuilder {
        <RecommendedActionAdConversionEventFunnelStepBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct RecommendedActionAdConversionEventFunnelStepBuilder {
    count: Option<i64>,
    event: Option<String>,
}

impl RecommendedActionAdConversionEventFunnelStepBuilder {
    pub fn count(mut self, value: i64) -> Self {
        self.count = Some(value);
        self
    }

    pub fn event(mut self, value: impl Into<String>) -> Self {
        self.event = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`RecommendedActionAdConversionEventFunnelStep`].
    /// This method will fail if any of the following fields are not set:
    /// - [`count`](RecommendedActionAdConversionEventFunnelStepBuilder::count)
    /// - [`event`](RecommendedActionAdConversionEventFunnelStepBuilder::event)
    pub fn build(self) -> Result<RecommendedActionAdConversionEventFunnelStep, BuildError> {
        Ok(RecommendedActionAdConversionEventFunnelStep {
            count: self
                .count
                .ok_or_else(|| BuildError::missing_field("count"))?,
            event: self
                .event
                .ok_or_else(|| BuildError::missing_field("event"))?,
        })
    }
}
