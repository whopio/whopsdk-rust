pub use crate::prelude::*;

/// How fast a page or a screen loaded. Times count from the start of the load, in milliseconds. Leave out a number that is not final, or that the client does not measure.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct EventInputPerformance {
    /// The number of those resources that the client's cache answered.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cached_resource_count: Option<i64>,
    /// Cumulative Layout Shift, a score with no unit.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers::option")]
    pub cls: Option<f64>,
    /// The CPU time that the load used.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cpu_ms: Option<i64>,
    /// The time until the first text or image showed (FCP).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub fcp_ms: Option<i64>,
    /// The number of frames that the screen drew while it was visible.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub frame_count: Option<i64>,
    /// The number of frames that took longer than 700 milliseconds.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub frozen_frame_count: Option<i64>,
    /// The time until the page that the server rendered took input.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub hydration_ms: Option<i64>,
    /// Interaction to Next Paint.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub inp_ms: Option<i64>,
    /// The time until the largest text block or image showed (LCP).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub lcp_ms: Option<i64>,
    /// How the load started.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub load_type: Option<EventInputPerformanceLoadType>,
    /// The number of resources that the load requested.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub resource_count: Option<i64>,
    /// The bytes of those resources on the network.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub resource_transfer_bytes: Option<i64>,
    /// The number of scripts that the load requested.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub script_count: Option<i64>,
    /// The bytes of those scripts after decompression.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub script_decoded_bytes: Option<i64>,
    /// The bytes of those scripts on the network.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub script_transfer_bytes: Option<i64>,
    /// The number of frames that took too long to draw.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub slow_frame_count: Option<i64>,
    /// Total Blocking Time.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tbt_ms: Option<i64>,
    /// Time to First Byte.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ttfb_ms: Option<i64>,
    /// Time to Initial Display. The client drew its first frame.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ttid_ms: Option<i64>,
}

impl EventInputPerformance {
    pub fn builder() -> EventInputPerformanceBuilder {
        <EventInputPerformanceBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct EventInputPerformanceBuilder {
    cached_resource_count: Option<i64>,
    cls: Option<f64>,
    cpu_ms: Option<i64>,
    fcp_ms: Option<i64>,
    frame_count: Option<i64>,
    frozen_frame_count: Option<i64>,
    hydration_ms: Option<i64>,
    inp_ms: Option<i64>,
    lcp_ms: Option<i64>,
    load_type: Option<EventInputPerformanceLoadType>,
    resource_count: Option<i64>,
    resource_transfer_bytes: Option<i64>,
    script_count: Option<i64>,
    script_decoded_bytes: Option<i64>,
    script_transfer_bytes: Option<i64>,
    slow_frame_count: Option<i64>,
    tbt_ms: Option<i64>,
    ttfb_ms: Option<i64>,
    ttid_ms: Option<i64>,
}

impl EventInputPerformanceBuilder {
    pub fn cached_resource_count(mut self, value: i64) -> Self {
        self.cached_resource_count = Some(value);
        self
    }

    pub fn cls(mut self, value: f64) -> Self {
        self.cls = Some(value);
        self
    }

    pub fn cpu_ms(mut self, value: i64) -> Self {
        self.cpu_ms = Some(value);
        self
    }

    pub fn fcp_ms(mut self, value: i64) -> Self {
        self.fcp_ms = Some(value);
        self
    }

    pub fn frame_count(mut self, value: i64) -> Self {
        self.frame_count = Some(value);
        self
    }

    pub fn frozen_frame_count(mut self, value: i64) -> Self {
        self.frozen_frame_count = Some(value);
        self
    }

    pub fn hydration_ms(mut self, value: i64) -> Self {
        self.hydration_ms = Some(value);
        self
    }

    pub fn inp_ms(mut self, value: i64) -> Self {
        self.inp_ms = Some(value);
        self
    }

    pub fn lcp_ms(mut self, value: i64) -> Self {
        self.lcp_ms = Some(value);
        self
    }

    pub fn load_type(mut self, value: EventInputPerformanceLoadType) -> Self {
        self.load_type = Some(value);
        self
    }

    pub fn resource_count(mut self, value: i64) -> Self {
        self.resource_count = Some(value);
        self
    }

    pub fn resource_transfer_bytes(mut self, value: i64) -> Self {
        self.resource_transfer_bytes = Some(value);
        self
    }

    pub fn script_count(mut self, value: i64) -> Self {
        self.script_count = Some(value);
        self
    }

    pub fn script_decoded_bytes(mut self, value: i64) -> Self {
        self.script_decoded_bytes = Some(value);
        self
    }

    pub fn script_transfer_bytes(mut self, value: i64) -> Self {
        self.script_transfer_bytes = Some(value);
        self
    }

    pub fn slow_frame_count(mut self, value: i64) -> Self {
        self.slow_frame_count = Some(value);
        self
    }

    pub fn tbt_ms(mut self, value: i64) -> Self {
        self.tbt_ms = Some(value);
        self
    }

    pub fn ttfb_ms(mut self, value: i64) -> Self {
        self.ttfb_ms = Some(value);
        self
    }

    pub fn ttid_ms(mut self, value: i64) -> Self {
        self.ttid_ms = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`EventInputPerformance`].
    pub fn build(self) -> Result<EventInputPerformance, BuildError> {
        Ok(EventInputPerformance {
            cached_resource_count: self.cached_resource_count,
            cls: self.cls,
            cpu_ms: self.cpu_ms,
            fcp_ms: self.fcp_ms,
            frame_count: self.frame_count,
            frozen_frame_count: self.frozen_frame_count,
            hydration_ms: self.hydration_ms,
            inp_ms: self.inp_ms,
            lcp_ms: self.lcp_ms,
            load_type: self.load_type,
            resource_count: self.resource_count,
            resource_transfer_bytes: self.resource_transfer_bytes,
            script_count: self.script_count,
            script_decoded_bytes: self.script_decoded_bytes,
            script_transfer_bytes: self.script_transfer_bytes,
            slow_frame_count: self.slow_frame_count,
            tbt_ms: self.tbt_ms,
            ttfb_ms: self.ttfb_ms,
            ttid_ms: self.ttid_ms,
        })
    }
}
