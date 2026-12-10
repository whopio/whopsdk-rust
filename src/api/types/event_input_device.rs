pub use crate::prelude::*;

/// The device that ran the client.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct EventInputDevice {
    /// The number of logical processors that the client can use.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub hardware_concurrency: Option<i64>,
    /// An ID that the client makes and keeps on the device.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<String>,
    /// The BCP 47 language tag, such as `en-US`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub locale: Option<String>,
    /// Where the device was when the event happened, as its location services report it. Send it only after the person allows location access. Whop sets the location of the IP address itself.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub location: Option<EventInputDeviceLocation>,
    /// The memory of the device, in gigabytes.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers::option")]
    pub memory_gb: Option<f64>,
    /// The hardware model, such as `iPhone16,2`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub model: Option<String>,
    /// The operating system, such as `iOS`, `Android`, `macOS` or `Windows`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub os: Option<String>,
    /// The version of the operating system.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub os_version: Option<String>,
    /// The height of the screen, in logical pixels.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub screen_height: Option<i64>,
    /// The width of the screen, in logical pixels.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub screen_width: Option<i64>,
    /// The IANA time zone, such as `America/New_York`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub timezone: Option<String>,
    /// The `User-Agent` header of the client. When a client sends the event with no credential, Whop reads it from the request if you leave it out.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub user_agent: Option<String>,
}

impl EventInputDevice {
    pub fn builder() -> EventInputDeviceBuilder {
        <EventInputDeviceBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct EventInputDeviceBuilder {
    hardware_concurrency: Option<i64>,
    id: Option<String>,
    locale: Option<String>,
    location: Option<EventInputDeviceLocation>,
    memory_gb: Option<f64>,
    model: Option<String>,
    os: Option<String>,
    os_version: Option<String>,
    screen_height: Option<i64>,
    screen_width: Option<i64>,
    timezone: Option<String>,
    user_agent: Option<String>,
}

impl EventInputDeviceBuilder {
    pub fn hardware_concurrency(mut self, value: i64) -> Self {
        self.hardware_concurrency = Some(value);
        self
    }

    pub fn id(mut self, value: impl Into<String>) -> Self {
        self.id = Some(value.into());
        self
    }

    pub fn locale(mut self, value: impl Into<String>) -> Self {
        self.locale = Some(value.into());
        self
    }

    pub fn location(mut self, value: EventInputDeviceLocation) -> Self {
        self.location = Some(value);
        self
    }

    pub fn memory_gb(mut self, value: f64) -> Self {
        self.memory_gb = Some(value);
        self
    }

    pub fn model(mut self, value: impl Into<String>) -> Self {
        self.model = Some(value.into());
        self
    }

    pub fn os(mut self, value: impl Into<String>) -> Self {
        self.os = Some(value.into());
        self
    }

    pub fn os_version(mut self, value: impl Into<String>) -> Self {
        self.os_version = Some(value.into());
        self
    }

    pub fn screen_height(mut self, value: i64) -> Self {
        self.screen_height = Some(value);
        self
    }

    pub fn screen_width(mut self, value: i64) -> Self {
        self.screen_width = Some(value);
        self
    }

    pub fn timezone(mut self, value: impl Into<String>) -> Self {
        self.timezone = Some(value.into());
        self
    }

    pub fn user_agent(mut self, value: impl Into<String>) -> Self {
        self.user_agent = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`EventInputDevice`].
    pub fn build(self) -> Result<EventInputDevice, BuildError> {
        Ok(EventInputDevice {
            hardware_concurrency: self.hardware_concurrency,
            id: self.id,
            locale: self.locale,
            location: self.location,
            memory_gb: self.memory_gb,
            model: self.model,
            os: self.os,
            os_version: self.os_version,
            screen_height: self.screen_height,
            screen_width: self.screen_width,
            timezone: self.timezone,
            user_agent: self.user_agent,
        })
    }
}
