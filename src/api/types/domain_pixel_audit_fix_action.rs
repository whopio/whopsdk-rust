pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct DomainPixelAuditFixAction {
    /// The new daily budget, with `set_daily_budget`. `null` for any other change.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub budget: Option<Money>,
    #[serde(default)]
    pub ids: Vec<String>,
    /// The conversion event the copies optimize for, with `relaunch_with_conversion_event`. `null` for any other change.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub new_conversion_event: Option<String>,
    /// The conversion event the affected ad groups optimize for now, with `relaunch_with_conversion_event`. Only copied ad groups on it switch. `null` for any other change.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub old_conversion_event: Option<String>,
    /// The change. `pause_ad_group`: pause the ad group in `ids`. `set_daily_budget`: set the daily budget of the campaign or ad group in `ids` to `budget`. `relaunch_with_conversion_event`: a launched ad group can't change its event. Duplicate each campaign in `ids`, then set `new_conversion_event` on each copied ad group that optimizes for `old_conversion_event`.
    pub r#type: DomainPixelAuditFixActionType,
}

impl DomainPixelAuditFixAction {
    pub fn builder() -> DomainPixelAuditFixActionBuilder {
        <DomainPixelAuditFixActionBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct DomainPixelAuditFixActionBuilder {
    budget: Option<Money>,
    ids: Option<Vec<String>>,
    new_conversion_event: Option<String>,
    old_conversion_event: Option<String>,
    r#type: Option<DomainPixelAuditFixActionType>,
}

impl DomainPixelAuditFixActionBuilder {
    pub fn budget(mut self, value: Money) -> Self {
        self.budget = Some(value);
        self
    }

    pub fn ids(mut self, value: Vec<String>) -> Self {
        self.ids = Some(value);
        self
    }

    pub fn new_conversion_event(mut self, value: impl Into<String>) -> Self {
        self.new_conversion_event = Some(value.into());
        self
    }

    pub fn old_conversion_event(mut self, value: impl Into<String>) -> Self {
        self.old_conversion_event = Some(value.into());
        self
    }

    pub fn r#type(mut self, value: DomainPixelAuditFixActionType) -> Self {
        self.r#type = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`DomainPixelAuditFixAction`].
    /// This method will fail if any of the following fields are not set:
    /// - [`ids`](DomainPixelAuditFixActionBuilder::ids)
    /// - [`r#type`](DomainPixelAuditFixActionBuilder::r#type)
    pub fn build(self) -> Result<DomainPixelAuditFixAction, BuildError> {
        Ok(DomainPixelAuditFixAction {
            budget: self.budget,
            ids: self.ids.ok_or_else(|| BuildError::missing_field("ids"))?,
            new_conversion_event: self.new_conversion_event,
            old_conversion_event: self.old_conversion_event,
            r#type: self
                .r#type
                .ok_or_else(|| BuildError::missing_field("r#type"))?,
        })
    }
}
