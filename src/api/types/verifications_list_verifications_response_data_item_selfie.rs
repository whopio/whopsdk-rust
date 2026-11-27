pub use crate::prelude::*;

/// Selfie check of the person. Individual verifications only. `null` when the verification has no selfie check.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct ListVerificationsResponseDataItemSelfie {
    /// How the selfie is taken. `liveness` is a live camera check. `upload` is a photo sent as a file.
    pub capture: ListVerificationsResponseDataItemSelfieCapture,
    /// Review result of the selfie check. `pending` until the review ends.
    pub status: ListVerificationsResponseDataItemSelfieStatus,
}

impl ListVerificationsResponseDataItemSelfie {
    pub fn builder() -> ListVerificationsResponseDataItemSelfieBuilder {
        <ListVerificationsResponseDataItemSelfieBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct ListVerificationsResponseDataItemSelfieBuilder {
    capture: Option<ListVerificationsResponseDataItemSelfieCapture>,
    status: Option<ListVerificationsResponseDataItemSelfieStatus>,
}

impl ListVerificationsResponseDataItemSelfieBuilder {
    pub fn capture(mut self, value: ListVerificationsResponseDataItemSelfieCapture) -> Self {
        self.capture = Some(value);
        self
    }

    pub fn status(mut self, value: ListVerificationsResponseDataItemSelfieStatus) -> Self {
        self.status = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`ListVerificationsResponseDataItemSelfie`].
    /// This method will fail if any of the following fields are not set:
    /// - [`capture`](ListVerificationsResponseDataItemSelfieBuilder::capture)
    /// - [`status`](ListVerificationsResponseDataItemSelfieBuilder::status)
    pub fn build(self) -> Result<ListVerificationsResponseDataItemSelfie, BuildError> {
        Ok(ListVerificationsResponseDataItemSelfie {
            capture: self
                .capture
                .ok_or_else(|| BuildError::missing_field("capture"))?,
            status: self
                .status
                .ok_or_else(|| BuildError::missing_field("status"))?,
        })
    }
}
