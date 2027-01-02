pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct PaymentQr {
    /// Exactly what the buyer must pay, in the charged currency.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub amount: Option<Money>,
    /// The code the buyer pastes into their payment app instead of scanning, such as Pix's copy-and-paste code. This lets them pay from the device showing the QR. Only present for methods that accept a pasted code.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub copy_code: Option<String>,
    /// A hosted page with the complete, printable instructions. If you would rather not render the details yourself, send the buyer here.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub document_url: Option<String>,
    /// When the code stops being payable, as an ISO 8601 timestamp.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub expires_at: Option<String>,
    /// An account key the buyer can pay to directly (Colombia's Bre-B llave), for apps that take a key instead of a scan.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub key: Option<String>,
    /// The QR code to show the buyer. `qr_format` says how to show it.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub qr_code: Option<String>,
    /// How to show `qr_code`. `text` means draw a QR code from it. `png_base64` means it is a base64-encoded PNG image. Show it as it is. Present whenever `qr_code` is.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub qr_format: Option<PaymentQrQrFormat>,
}

impl PaymentQr {
    pub fn builder() -> PaymentQrBuilder {
        <PaymentQrBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct PaymentQrBuilder {
    amount: Option<Money>,
    copy_code: Option<String>,
    document_url: Option<String>,
    expires_at: Option<String>,
    key: Option<String>,
    qr_code: Option<String>,
    qr_format: Option<PaymentQrQrFormat>,
}

impl PaymentQrBuilder {
    pub fn amount(mut self, value: Money) -> Self {
        self.amount = Some(value);
        self
    }

    pub fn copy_code(mut self, value: impl Into<String>) -> Self {
        self.copy_code = Some(value.into());
        self
    }

    pub fn document_url(mut self, value: impl Into<String>) -> Self {
        self.document_url = Some(value.into());
        self
    }

    pub fn expires_at(mut self, value: impl Into<String>) -> Self {
        self.expires_at = Some(value.into());
        self
    }

    pub fn key(mut self, value: impl Into<String>) -> Self {
        self.key = Some(value.into());
        self
    }

    pub fn qr_code(mut self, value: impl Into<String>) -> Self {
        self.qr_code = Some(value.into());
        self
    }

    pub fn qr_format(mut self, value: PaymentQrQrFormat) -> Self {
        self.qr_format = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`PaymentQr`].
    pub fn build(self) -> Result<PaymentQr, BuildError> {
        Ok(PaymentQr {
            amount: self.amount,
            copy_code: self.copy_code,
            document_url: self.document_url,
            expires_at: self.expires_at,
            key: self.key,
            qr_code: self.qr_code,
            qr_format: self.qr_format,
        })
    }
}
