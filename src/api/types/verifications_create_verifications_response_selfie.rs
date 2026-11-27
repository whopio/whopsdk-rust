pub use crate::prelude::*;

/// Selfie check of the person. Individual verifications only. `null` when the verification has no selfie check.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct CreateVerificationsResponseSelfie {
    /// How the selfie is taken. `liveness` is a live camera check. `upload` is a photo sent as a file.
    pub capture: CreateVerificationsResponseSelfieCapture,
    /// Review result of the selfie check. `pending` until the review ends.
    pub status: CreateVerificationsResponseSelfieStatus,
}

impl CreateVerificationsResponseSelfie {
    pub fn builder() -> CreateVerificationsResponseSelfieBuilder {
        <CreateVerificationsResponseSelfieBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct CreateVerificationsResponseSelfieBuilder {
    capture: Option<CreateVerificationsResponseSelfieCapture>,
    status: Option<CreateVerificationsResponseSelfieStatus>,
}

impl CreateVerificationsResponseSelfieBuilder {
    pub fn capture(mut self, value: CreateVerificationsResponseSelfieCapture) -> Self {
        self.capture = Some(value);
        self
    }

    pub fn status(mut self, value: CreateVerificationsResponseSelfieStatus) -> Self {
        self.status = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`CreateVerificationsResponseSelfie`].
    /// This method will fail if any of the following fields are not set:
    /// - [`capture`](CreateVerificationsResponseSelfieBuilder::capture)
    /// - [`status`](CreateVerificationsResponseSelfieBuilder::status)
    pub fn build(self) -> Result<CreateVerificationsResponseSelfie, BuildError> {
        Ok(CreateVerificationsResponseSelfie {
            capture: self
                .capture
                .ok_or_else(|| BuildError::missing_field("capture"))?,
            status: self
                .status
                .ok_or_else(|| BuildError::missing_field("status"))?,
        })
    }
}
