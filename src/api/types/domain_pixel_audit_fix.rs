pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct DomainPixelAuditFix {
    /// The change in the ads dashboard that makes the whole fix in one click, while it still applies to the account's campaigns. `null` when the fix is on the site, needs more than one change, or you can't read the account's ad campaigns.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub action: Option<DomainPixelAuditFixAction>,
    #[serde(default)]
    pub campaign_ids: Vec<String>,
    /// Whether the account's campaigns already have the change `action` makes: the daily budget is the recommended amount, or the ad group is paused. A done fix has no `action`. `false` when you can't read the account's ad campaigns.
    #[serde(default)]
    pub done: bool,
    #[serde(default)]
    pub kinds: Vec<DomainPixelAuditFixKindsItem>,
    /// The last day those campaigns spent, as an ISO 8601 date. `null` when they spent nothing in the last 30 days.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub last_spend_date: Option<String>,
    /// The recording that shows the problem, from `recordings`. `null` when no recording shows it.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub recording_id: Option<String>,
    /// How many seconds into that recording the problem shows.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers::option")]
    pub recording_seconds: Option<f64>,
    /// A CSS selector for the element at fault on the recorded page, when there is one.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub selector: Option<String>,
    /// What goes wrong and how big it is, in one plain sentence with the account's own numbers.
    #[serde(default)]
    pub sentence: String,
    /// What the campaigns this problem costs spent in the last 30 days. `null` when it costs no campaign.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub spend: Option<Money>,
    /// The problem in a few plain words.
    #[serde(default)]
    pub title: String,
}

impl DomainPixelAuditFix {
    pub fn builder() -> DomainPixelAuditFixBuilder {
        <DomainPixelAuditFixBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct DomainPixelAuditFixBuilder {
    action: Option<DomainPixelAuditFixAction>,
    campaign_ids: Option<Vec<String>>,
    done: Option<bool>,
    kinds: Option<Vec<DomainPixelAuditFixKindsItem>>,
    last_spend_date: Option<String>,
    recording_id: Option<String>,
    recording_seconds: Option<f64>,
    selector: Option<String>,
    sentence: Option<String>,
    spend: Option<Money>,
    title: Option<String>,
}

impl DomainPixelAuditFixBuilder {
    pub fn action(mut self, value: DomainPixelAuditFixAction) -> Self {
        self.action = Some(value);
        self
    }

    pub fn campaign_ids(mut self, value: Vec<String>) -> Self {
        self.campaign_ids = Some(value);
        self
    }

    pub fn done(mut self, value: bool) -> Self {
        self.done = Some(value);
        self
    }

    pub fn kinds(mut self, value: Vec<DomainPixelAuditFixKindsItem>) -> Self {
        self.kinds = Some(value);
        self
    }

    pub fn last_spend_date(mut self, value: impl Into<String>) -> Self {
        self.last_spend_date = Some(value.into());
        self
    }

    pub fn recording_id(mut self, value: impl Into<String>) -> Self {
        self.recording_id = Some(value.into());
        self
    }

    pub fn recording_seconds(mut self, value: f64) -> Self {
        self.recording_seconds = Some(value);
        self
    }

    pub fn selector(mut self, value: impl Into<String>) -> Self {
        self.selector = Some(value.into());
        self
    }

    pub fn sentence(mut self, value: impl Into<String>) -> Self {
        self.sentence = Some(value.into());
        self
    }

    pub fn spend(mut self, value: Money) -> Self {
        self.spend = Some(value);
        self
    }

    pub fn title(mut self, value: impl Into<String>) -> Self {
        self.title = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`DomainPixelAuditFix`].
    /// This method will fail if any of the following fields are not set:
    /// - [`campaign_ids`](DomainPixelAuditFixBuilder::campaign_ids)
    /// - [`done`](DomainPixelAuditFixBuilder::done)
    /// - [`kinds`](DomainPixelAuditFixBuilder::kinds)
    /// - [`sentence`](DomainPixelAuditFixBuilder::sentence)
    /// - [`title`](DomainPixelAuditFixBuilder::title)
    pub fn build(self) -> Result<DomainPixelAuditFix, BuildError> {
        Ok(DomainPixelAuditFix {
            action: self.action,
            campaign_ids: self
                .campaign_ids
                .ok_or_else(|| BuildError::missing_field("campaign_ids"))?,
            done: self.done.ok_or_else(|| BuildError::missing_field("done"))?,
            kinds: self
                .kinds
                .ok_or_else(|| BuildError::missing_field("kinds"))?,
            last_spend_date: self.last_spend_date,
            recording_id: self.recording_id,
            recording_seconds: self.recording_seconds,
            selector: self.selector,
            sentence: self
                .sentence
                .ok_or_else(|| BuildError::missing_field("sentence"))?,
            spend: self.spend,
            title: self
                .title
                .ok_or_else(|| BuildError::missing_field("title"))?,
        })
    }
}
