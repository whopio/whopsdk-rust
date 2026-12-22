pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct Webhook {
    /// The API version used to format payloads sent to this webhook endpoint.
    pub api_version: WebhookApiVersion,
    /// The API version date for this endpoint, or `null` if unpinned. Event payloads match REST responses for that version.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub api_version_date: Option<String>,
    /// Whether events are sent for child resources. For example, if the webhook is on an account, enabling this sends events only from its subaccounts.
    #[serde(default)]
    pub child_resource_events: bool,
    /// Number of consecutive deliveries whose first attempt to this endpoint failed since it last accepted one. Later retries of the same delivery do not increment it. Resets to `0` when a delivery succeeds or the webhook is re-enabled.
    #[serde(default)]
    pub consecutive_failures: i64,
    /// When the webhook was created, as an ISO 8601 timestamp.
    #[serde(default)]
    pub created_at: String,
    /// When Whop automatically disabled this webhook, as an ISO 8601 timestamp. `null` unless the webhook was disabled by Whop; a webhook you disabled yourself has `enabled: false` and a `null` `disabled_at`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub disabled_at: Option<String>,
    /// Why Whop disabled this webhook. `delivery_failures` means every delivery failed for 3 days straight. `blocked_destination` means the URL resolved to a private or internal network address, which Whop never delivers to. `null` when `disabled_at` is `null`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub disabled_reason: Option<WebhookDisabledReason>,
    /// Whether this webhook endpoint is currently active and receiving events.
    #[serde(default)]
    pub enabled: bool,
    #[serde(default)]
    pub events: Vec<WebhookEventsItem>,
    /// When the current failure streak began, as an ISO 8601 timestamp. Unlike `last_failure_at`, this is set on the streak's first failed attempt, so it shows an endpoint that is failing right now. `null` when the endpoint is healthy.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub failing_since: Option<String>,
    /// Webhook ID, prefixed `hook_`.
    #[serde(default)]
    pub id: String,
    /// When a delivery to this endpoint most recently failed after exhausting retries, as an ISO 8601 timestamp. `null` if no delivery has ever failed.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub last_failure_at: Option<String>,
    /// ID of the resource (account, app or user) this webhook is attached to.
    #[serde(default)]
    pub resource_id: String,
    /// When the endpoint last answered a test event with a 2xx response, as an ISO 8601 timestamp. A new `url` resets it. `null` when no passed test is recorded for the current `url`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub test_passed_at: Option<String>,
    #[serde(default)]
    pub testable_events: Vec<WebhookTestableEventsItem>,
    /// A label for this webhook endpoint, such as `Production`, shown in the dashboard. `null` if no title was set.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub title: Option<String>,
    /// Destination URL where webhook payloads are delivered via HTTP POST.
    #[serde(default)]
    pub url: String,
    /// Secret key used to sign webhook payloads. Use it to verify the HMAC signature of each delivery. Returned in the create response. `null` on later reads by API keys and OAuth apps.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub webhook_secret: Option<String>,
}

impl Webhook {
    pub fn builder() -> WebhookBuilder {
        <WebhookBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct WebhookBuilder {
    api_version: Option<WebhookApiVersion>,
    api_version_date: Option<String>,
    child_resource_events: Option<bool>,
    consecutive_failures: Option<i64>,
    created_at: Option<String>,
    disabled_at: Option<String>,
    disabled_reason: Option<WebhookDisabledReason>,
    enabled: Option<bool>,
    events: Option<Vec<WebhookEventsItem>>,
    failing_since: Option<String>,
    id: Option<String>,
    last_failure_at: Option<String>,
    resource_id: Option<String>,
    test_passed_at: Option<String>,
    testable_events: Option<Vec<WebhookTestableEventsItem>>,
    title: Option<String>,
    url: Option<String>,
    webhook_secret: Option<String>,
}

impl WebhookBuilder {
    pub fn api_version(mut self, value: WebhookApiVersion) -> Self {
        self.api_version = Some(value);
        self
    }

    pub fn api_version_date(mut self, value: impl Into<String>) -> Self {
        self.api_version_date = Some(value.into());
        self
    }

    pub fn child_resource_events(mut self, value: bool) -> Self {
        self.child_resource_events = Some(value);
        self
    }

    pub fn consecutive_failures(mut self, value: i64) -> Self {
        self.consecutive_failures = Some(value);
        self
    }

    pub fn created_at(mut self, value: impl Into<String>) -> Self {
        self.created_at = Some(value.into());
        self
    }

    pub fn disabled_at(mut self, value: impl Into<String>) -> Self {
        self.disabled_at = Some(value.into());
        self
    }

    pub fn disabled_reason(mut self, value: WebhookDisabledReason) -> Self {
        self.disabled_reason = Some(value);
        self
    }

    pub fn enabled(mut self, value: bool) -> Self {
        self.enabled = Some(value);
        self
    }

    pub fn events(mut self, value: Vec<WebhookEventsItem>) -> Self {
        self.events = Some(value);
        self
    }

    pub fn failing_since(mut self, value: impl Into<String>) -> Self {
        self.failing_since = Some(value.into());
        self
    }

    pub fn id(mut self, value: impl Into<String>) -> Self {
        self.id = Some(value.into());
        self
    }

    pub fn last_failure_at(mut self, value: impl Into<String>) -> Self {
        self.last_failure_at = Some(value.into());
        self
    }

    pub fn resource_id(mut self, value: impl Into<String>) -> Self {
        self.resource_id = Some(value.into());
        self
    }

    pub fn test_passed_at(mut self, value: impl Into<String>) -> Self {
        self.test_passed_at = Some(value.into());
        self
    }

    pub fn testable_events(mut self, value: Vec<WebhookTestableEventsItem>) -> Self {
        self.testable_events = Some(value);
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

    pub fn webhook_secret(mut self, value: impl Into<String>) -> Self {
        self.webhook_secret = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`Webhook`].
    /// This method will fail if any of the following fields are not set:
    /// - [`api_version`](WebhookBuilder::api_version)
    /// - [`child_resource_events`](WebhookBuilder::child_resource_events)
    /// - [`consecutive_failures`](WebhookBuilder::consecutive_failures)
    /// - [`created_at`](WebhookBuilder::created_at)
    /// - [`enabled`](WebhookBuilder::enabled)
    /// - [`events`](WebhookBuilder::events)
    /// - [`id`](WebhookBuilder::id)
    /// - [`resource_id`](WebhookBuilder::resource_id)
    /// - [`testable_events`](WebhookBuilder::testable_events)
    /// - [`url`](WebhookBuilder::url)
    pub fn build(self) -> Result<Webhook, BuildError> {
        Ok(Webhook {
            api_version: self
                .api_version
                .ok_or_else(|| BuildError::missing_field("api_version"))?,
            api_version_date: self.api_version_date,
            child_resource_events: self
                .child_resource_events
                .ok_or_else(|| BuildError::missing_field("child_resource_events"))?,
            consecutive_failures: self
                .consecutive_failures
                .ok_or_else(|| BuildError::missing_field("consecutive_failures"))?,
            created_at: self
                .created_at
                .ok_or_else(|| BuildError::missing_field("created_at"))?,
            disabled_at: self.disabled_at,
            disabled_reason: self.disabled_reason,
            enabled: self
                .enabled
                .ok_or_else(|| BuildError::missing_field("enabled"))?,
            events: self
                .events
                .ok_or_else(|| BuildError::missing_field("events"))?,
            failing_since: self.failing_since,
            id: self.id.ok_or_else(|| BuildError::missing_field("id"))?,
            last_failure_at: self.last_failure_at,
            resource_id: self
                .resource_id
                .ok_or_else(|| BuildError::missing_field("resource_id"))?,
            test_passed_at: self.test_passed_at,
            testable_events: self
                .testable_events
                .ok_or_else(|| BuildError::missing_field("testable_events"))?,
            title: self.title,
            url: self.url.ok_or_else(|| BuildError::missing_field("url"))?,
            webhook_secret: self.webhook_secret,
        })
    }
}
