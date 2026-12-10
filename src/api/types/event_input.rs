pub use crate::prelude::*;

/// One event: an actor did something, and the event says what it means.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct EventInput {
    /// The account the event belongs to, prefixed `biz_`.
    #[serde(default)]
    pub account_id: String,
    /// The person who did the act, and what you know about them.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub actor: Option<EventInputActor>,
    /// The postal address that the event is about, such as the billing address of a purchase.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub address: Option<EventInputAddress>,
    /// The share of events that the client kept, from 0 to 1. Leave it out when the client sends every event.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers::option")]
    pub applied_sample_rate: Option<f64>,
    /// The software that the actor used.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub client: Option<EventInputClient>,
    /// Your ID for this fact, such as an order number. Send the same key when a browser and a server report one fact. Whop merges the events of an account that have the same key.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub deduplication_key: Option<String>,
    /// The device that ran the client.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub device: Option<EventInputDevice>,
    /// How long the act took, in milliseconds, such as the watch time of an `impression`. On a `log` event named `load`, the time until the page showed its content and took input.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub duration_ms: Option<i64>,
    /// Why the act failed, or the error that the client saw. Send it with the `failure` outcome, or on a `log` event named `error`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub error: Option<EventInputError>,
    /// The lines that the event is about, such as the lines of a cart or a purchase. The event's `value` is the total of the lines.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub items: Option<Vec<EventInputItemsItem>>,
    /// Other properties of the event, keyed in snake_case, such as `plan_interval`. A key never repeats a field of the event. Each key has up to 64 characters.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub metadata: Option<HashMap<String, String>>,
    /// What the event means, in snake_case, such as `lead` or `purchase`. Use a standard name when one applies, else your own name. It never repeats `type`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    /// The client's connection, as the client rates it. Whop sets the IP address and the location from the request.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub network: Option<EventInputNetwork>,
    /// When the event happened, as an ISO 8601 timestamp by the sender's clock. It must be in the last 5 minutes. Leave it out to use the time that Whop received the event.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    #[serde(with = "crate::core::flexible_datetime::offset::option")]
    pub occurred_at: Option<DateTime<FixedOffset>>,
    /// Whether the act succeeded. Leave it out when the act has no result, or when you do not know it.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub outcome: Option<EventInputOutcome>,
    /// The page on the web, or the screen in an app. Sizes are in logical pixels.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub page: Option<EventInputPage>,
    /// How fast a page or a screen loaded. Times count from the start of the load, in milliseconds. Leave out a number that is not final, or that the client does not measure.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub performance: Option<EventInputPerformance>,
    /// When the client sent the event, as an ISO 8601 timestamp by the client's clock. Send it with `occurred_at` when the client holds events before it sends them. Whop uses the two times to correct the client's clock.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    #[serde(with = "crate::core::flexible_datetime::offset::option")]
    pub sent_at: Option<DateTime<FixedOffset>>,
    /// The library that built the event.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub source: Option<EventInputSource>,
    /// The main thing that the actor acted on, such as the product of a product page.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub subject: Option<EventInputSubject>,
    /// The element of an `impression` or a `click`. Positions and sizes are in logical pixels from the top-left corner of the page content.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub target_element: Option<EventInputTargetElement>,
    /// The main words that the actor wrote, such as a search term or the message of a form. Never send text that a system or a model wrote.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub text: Option<String>,
    /// What the actor did. A `view` is a page or a screen that became visible. A `submit` is input that the actor confirmed, such as a form. A `create` is a thing that the actor made, such as an order. A `log` is a fact that software recorded when nobody acted, such as an error.
    pub r#type: EventInputType,
    /// What the event is worth, such as the price of a purchase. An event has one value.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub value: Option<EventInputValue>,
}

impl EventInput {
    pub fn builder() -> EventInputBuilder {
        <EventInputBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct EventInputBuilder {
    account_id: Option<String>,
    actor: Option<EventInputActor>,
    address: Option<EventInputAddress>,
    applied_sample_rate: Option<f64>,
    client: Option<EventInputClient>,
    deduplication_key: Option<String>,
    device: Option<EventInputDevice>,
    duration_ms: Option<i64>,
    error: Option<EventInputError>,
    items: Option<Vec<EventInputItemsItem>>,
    metadata: Option<HashMap<String, String>>,
    name: Option<String>,
    network: Option<EventInputNetwork>,
    occurred_at: Option<DateTime<FixedOffset>>,
    outcome: Option<EventInputOutcome>,
    page: Option<EventInputPage>,
    performance: Option<EventInputPerformance>,
    sent_at: Option<DateTime<FixedOffset>>,
    source: Option<EventInputSource>,
    subject: Option<EventInputSubject>,
    target_element: Option<EventInputTargetElement>,
    text: Option<String>,
    r#type: Option<EventInputType>,
    value: Option<EventInputValue>,
}

impl EventInputBuilder {
    pub fn account_id(mut self, value: impl Into<String>) -> Self {
        self.account_id = Some(value.into());
        self
    }

    pub fn actor(mut self, value: EventInputActor) -> Self {
        self.actor = Some(value);
        self
    }

    pub fn address(mut self, value: EventInputAddress) -> Self {
        self.address = Some(value);
        self
    }

    pub fn applied_sample_rate(mut self, value: f64) -> Self {
        self.applied_sample_rate = Some(value);
        self
    }

    pub fn client(mut self, value: EventInputClient) -> Self {
        self.client = Some(value);
        self
    }

    pub fn deduplication_key(mut self, value: impl Into<String>) -> Self {
        self.deduplication_key = Some(value.into());
        self
    }

    pub fn device(mut self, value: EventInputDevice) -> Self {
        self.device = Some(value);
        self
    }

    pub fn duration_ms(mut self, value: i64) -> Self {
        self.duration_ms = Some(value);
        self
    }

    pub fn error(mut self, value: EventInputError) -> Self {
        self.error = Some(value);
        self
    }

    pub fn items(mut self, value: Vec<EventInputItemsItem>) -> Self {
        self.items = Some(value);
        self
    }

    pub fn metadata(mut self, value: HashMap<String, String>) -> Self {
        self.metadata = Some(value);
        self
    }

    pub fn name(mut self, value: impl Into<String>) -> Self {
        self.name = Some(value.into());
        self
    }

    pub fn network(mut self, value: EventInputNetwork) -> Self {
        self.network = Some(value);
        self
    }

    pub fn occurred_at(mut self, value: DateTime<FixedOffset>) -> Self {
        self.occurred_at = Some(value);
        self
    }

    pub fn outcome(mut self, value: EventInputOutcome) -> Self {
        self.outcome = Some(value);
        self
    }

    pub fn page(mut self, value: EventInputPage) -> Self {
        self.page = Some(value);
        self
    }

    pub fn performance(mut self, value: EventInputPerformance) -> Self {
        self.performance = Some(value);
        self
    }

    pub fn sent_at(mut self, value: DateTime<FixedOffset>) -> Self {
        self.sent_at = Some(value);
        self
    }

    pub fn source(mut self, value: EventInputSource) -> Self {
        self.source = Some(value);
        self
    }

    pub fn subject(mut self, value: EventInputSubject) -> Self {
        self.subject = Some(value);
        self
    }

    pub fn target_element(mut self, value: EventInputTargetElement) -> Self {
        self.target_element = Some(value);
        self
    }

    pub fn text(mut self, value: impl Into<String>) -> Self {
        self.text = Some(value.into());
        self
    }

    pub fn r#type(mut self, value: EventInputType) -> Self {
        self.r#type = Some(value);
        self
    }

    pub fn value(mut self, value: EventInputValue) -> Self {
        self.value = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`EventInput`].
    /// This method will fail if any of the following fields are not set:
    /// - [`account_id`](EventInputBuilder::account_id)
    /// - [`r#type`](EventInputBuilder::r#type)
    pub fn build(self) -> Result<EventInput, BuildError> {
        Ok(EventInput {
            account_id: self
                .account_id
                .ok_or_else(|| BuildError::missing_field("account_id"))?,
            actor: self.actor,
            address: self.address,
            applied_sample_rate: self.applied_sample_rate,
            client: self.client,
            deduplication_key: self.deduplication_key,
            device: self.device,
            duration_ms: self.duration_ms,
            error: self.error,
            items: self.items,
            metadata: self.metadata,
            name: self.name,
            network: self.network,
            occurred_at: self.occurred_at,
            outcome: self.outcome,
            page: self.page,
            performance: self.performance,
            sent_at: self.sent_at,
            source: self.source,
            subject: self.subject,
            target_element: self.target_element,
            text: self.text,
            r#type: self
                .r#type
                .ok_or_else(|| BuildError::missing_field("r#type"))?,
            value: self.value,
        })
    }
}
