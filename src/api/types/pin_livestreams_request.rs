pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct PinLivestreamsRequest {
    /// ID of the livestreams experience that `position` counts in, prefixed `exp_`. Required with `position` when the livestream is in more than one experience.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub experience_id: Option<String>,
    /// Zero-based index in the experience's pinned livestreams after the change. Omit it to put a new pin first or keep an existing pin in place.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub position: Option<i64>,
}

impl PinLivestreamsRequest {
    pub fn builder() -> PinLivestreamsRequestBuilder {
        <PinLivestreamsRequestBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct PinLivestreamsRequestBuilder {
    experience_id: Option<String>,
    position: Option<i64>,
}

impl PinLivestreamsRequestBuilder {
    pub fn experience_id(mut self, value: impl Into<String>) -> Self {
        self.experience_id = Some(value.into());
        self
    }

    pub fn position(mut self, value: i64) -> Self {
        self.position = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`PinLivestreamsRequest`].
    pub fn build(self) -> Result<PinLivestreamsRequest, BuildError> {
        Ok(PinLivestreamsRequest {
            experience_id: self.experience_id,
            position: self.position,
        })
    }
}
