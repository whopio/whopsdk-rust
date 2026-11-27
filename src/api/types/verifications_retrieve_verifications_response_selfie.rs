pub use crate::prelude::*;

/// Selfie check of the person. Individual verifications only. `null` when the verification has no selfie check.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct RetrieveVerificationsResponseSelfie {
    /// How the selfie is taken. `liveness` is a live camera check. `upload` is a photo sent as a file.
    pub capture: RetrieveVerificationsResponseSelfieCapture,
    /// Review result of the selfie check. `pending` until the review ends.
    pub status: RetrieveVerificationsResponseSelfieStatus,
}

impl RetrieveVerificationsResponseSelfie {
    pub fn builder() -> RetrieveVerificationsResponseSelfieBuilder {
        <RetrieveVerificationsResponseSelfieBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct RetrieveVerificationsResponseSelfieBuilder {
    capture: Option<RetrieveVerificationsResponseSelfieCapture>,
    status: Option<RetrieveVerificationsResponseSelfieStatus>,
}

impl RetrieveVerificationsResponseSelfieBuilder {
    pub fn capture(mut self, value: RetrieveVerificationsResponseSelfieCapture) -> Self {
        self.capture = Some(value);
        self
    }

    pub fn status(mut self, value: RetrieveVerificationsResponseSelfieStatus) -> Self {
        self.status = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`RetrieveVerificationsResponseSelfie`].
    /// This method will fail if any of the following fields are not set:
    /// - [`capture`](RetrieveVerificationsResponseSelfieBuilder::capture)
    /// - [`status`](RetrieveVerificationsResponseSelfieBuilder::status)
    pub fn build(self) -> Result<RetrieveVerificationsResponseSelfie, BuildError> {
        Ok(RetrieveVerificationsResponseSelfie {
            capture: self
                .capture
                .ok_or_else(|| BuildError::missing_field("capture"))?,
            status: self
                .status
                .ok_or_else(|| BuildError::missing_field("status"))?,
        })
    }
}
