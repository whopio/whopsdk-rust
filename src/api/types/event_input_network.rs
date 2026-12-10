pub use crate::prelude::*;

/// The client's connection, as the client rates it. Whop sets the IP address and the location from the request.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct EventInputNetwork {
    /// The download speed that the client estimates, in megabits per second.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers::option")]
    pub downlink_mbps: Option<f64>,
    /// The class of the connection, as the Network Information API reports it.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub effective_type: Option<EventInputNetworkEffectiveType>,
    /// The round-trip time that the client estimates, in milliseconds.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub rtt_ms: Option<i64>,
}

impl EventInputNetwork {
    pub fn builder() -> EventInputNetworkBuilder {
        <EventInputNetworkBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct EventInputNetworkBuilder {
    downlink_mbps: Option<f64>,
    effective_type: Option<EventInputNetworkEffectiveType>,
    rtt_ms: Option<i64>,
}

impl EventInputNetworkBuilder {
    pub fn downlink_mbps(mut self, value: f64) -> Self {
        self.downlink_mbps = Some(value);
        self
    }

    pub fn effective_type(mut self, value: EventInputNetworkEffectiveType) -> Self {
        self.effective_type = Some(value);
        self
    }

    pub fn rtt_ms(mut self, value: i64) -> Self {
        self.rtt_ms = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`EventInputNetwork`].
    pub fn build(self) -> Result<EventInputNetwork, BuildError> {
        Ok(EventInputNetwork {
            downlink_mbps: self.downlink_mbps,
            effective_type: self.effective_type,
            rtt_ms: self.rtt_ms,
        })
    }
}
