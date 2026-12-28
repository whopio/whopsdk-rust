pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct StartLivestreamsRequest {
    /// When `true`, members get a notification that the livestream is live. Defaults to `true`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub notify_members: Option<bool>,
}

impl StartLivestreamsRequest {
    pub fn builder() -> StartLivestreamsRequestBuilder {
        <StartLivestreamsRequestBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct StartLivestreamsRequestBuilder {
    notify_members: Option<bool>,
}

impl StartLivestreamsRequestBuilder {
    pub fn notify_members(mut self, value: bool) -> Self {
        self.notify_members = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`StartLivestreamsRequest`].
    pub fn build(self) -> Result<StartLivestreamsRequest, BuildError> {
        Ok(StartLivestreamsRequest {
            notify_members: self.notify_members,
        })
    }
}
