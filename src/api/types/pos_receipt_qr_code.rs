pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct PosReceiptQrCode {
    /// Text printed under the QR code, up to 40 characters. An empty string prints a default label for the `type`.
    #[serde(default)]
    pub label: String,
    /// Destination of the QR code. `reviews` and `website` open the account's store page. `instagram`, `tiktok` and `x` open the profile in `value`. `custom` opens the HTTPS link in `value`.
    pub r#type: PosReceiptQrCodeType,
    /// Social handle or HTTPS link that the QR code opens, up to 200 characters. Empty for `reviews` and `website`.
    #[serde(default)]
    pub value: String,
}

impl PosReceiptQrCode {
    pub fn builder() -> PosReceiptQrCodeBuilder {
        <PosReceiptQrCodeBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct PosReceiptQrCodeBuilder {
    label: Option<String>,
    r#type: Option<PosReceiptQrCodeType>,
    value: Option<String>,
}

impl PosReceiptQrCodeBuilder {
    pub fn label(mut self, value: impl Into<String>) -> Self {
        self.label = Some(value.into());
        self
    }

    pub fn r#type(mut self, value: PosReceiptQrCodeType) -> Self {
        self.r#type = Some(value);
        self
    }

    pub fn value(mut self, value: impl Into<String>) -> Self {
        self.value = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`PosReceiptQrCode`].
    /// This method will fail if any of the following fields are not set:
    /// - [`label`](PosReceiptQrCodeBuilder::label)
    /// - [`r#type`](PosReceiptQrCodeBuilder::r#type)
    /// - [`value`](PosReceiptQrCodeBuilder::value)
    pub fn build(self) -> Result<PosReceiptQrCode, BuildError> {
        Ok(PosReceiptQrCode {
            label: self
                .label
                .ok_or_else(|| BuildError::missing_field("label"))?,
            r#type: self
                .r#type
                .ok_or_else(|| BuildError::missing_field("r#type"))?,
            value: self
                .value
                .ok_or_else(|| BuildError::missing_field("value"))?,
        })
    }
}
