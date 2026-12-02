pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct UpdatePreferencesRequestPosReceiptQrCodesItem {
    /// Text printed under the QR code. An empty string prints a default label for the `type`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub label: Option<String>,
    /// Destination of the QR code.
    pub r#type: UpdatePreferencesRequestPosReceiptQrCodesItemType,
    /// Social handle or HTTPS link that the QR code opens.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub value: Option<String>,
}

impl UpdatePreferencesRequestPosReceiptQrCodesItem {
    pub fn builder() -> UpdatePreferencesRequestPosReceiptQrCodesItemBuilder {
        <UpdatePreferencesRequestPosReceiptQrCodesItemBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct UpdatePreferencesRequestPosReceiptQrCodesItemBuilder {
    label: Option<String>,
    r#type: Option<UpdatePreferencesRequestPosReceiptQrCodesItemType>,
    value: Option<String>,
}

impl UpdatePreferencesRequestPosReceiptQrCodesItemBuilder {
    pub fn label(mut self, value: impl Into<String>) -> Self {
        self.label = Some(value.into());
        self
    }

    pub fn r#type(mut self, value: UpdatePreferencesRequestPosReceiptQrCodesItemType) -> Self {
        self.r#type = Some(value);
        self
    }

    pub fn value(mut self, value: impl Into<String>) -> Self {
        self.value = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`UpdatePreferencesRequestPosReceiptQrCodesItem`].
    /// This method will fail if any of the following fields are not set:
    /// - [`r#type`](UpdatePreferencesRequestPosReceiptQrCodesItemBuilder::r#type)
    pub fn build(self) -> Result<UpdatePreferencesRequestPosReceiptQrCodesItem, BuildError> {
        Ok(UpdatePreferencesRequestPosReceiptQrCodesItem {
            label: self.label,
            r#type: self
                .r#type
                .ok_or_else(|| BuildError::missing_field("r#type"))?,
            value: self.value,
        })
    }
}
