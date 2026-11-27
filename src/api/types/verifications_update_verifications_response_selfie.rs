pub use crate::prelude::*;

/// Selfie check of the person. Individual verifications only. `null` when the verification has no selfie check.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct UpdateVerificationsResponseSelfie {
    /// How the selfie is taken. `liveness` is a live camera check. `upload` is a photo sent as a file.
    pub capture: UpdateVerificationsResponseSelfieCapture,
    /// Review result of the selfie check. `pending` until the review ends.
    pub status: UpdateVerificationsResponseSelfieStatus,
}

impl UpdateVerificationsResponseSelfie {
    pub fn builder() -> UpdateVerificationsResponseSelfieBuilder {
        <UpdateVerificationsResponseSelfieBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct UpdateVerificationsResponseSelfieBuilder {
    capture: Option<UpdateVerificationsResponseSelfieCapture>,
    status: Option<UpdateVerificationsResponseSelfieStatus>,
}

impl UpdateVerificationsResponseSelfieBuilder {
    pub fn capture(mut self, value: UpdateVerificationsResponseSelfieCapture) -> Self {
        self.capture = Some(value);
        self
    }

    pub fn status(mut self, value: UpdateVerificationsResponseSelfieStatus) -> Self {
        self.status = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`UpdateVerificationsResponseSelfie`].
    /// This method will fail if any of the following fields are not set:
    /// - [`capture`](UpdateVerificationsResponseSelfieBuilder::capture)
    /// - [`status`](UpdateVerificationsResponseSelfieBuilder::status)
    pub fn build(self) -> Result<UpdateVerificationsResponseSelfie, BuildError> {
        Ok(UpdateVerificationsResponseSelfie {
            capture: self
                .capture
                .ok_or_else(|| BuildError::missing_field("capture"))?,
            status: self
                .status
                .ok_or_else(|| BuildError::missing_field("status"))?,
        })
    }
}
