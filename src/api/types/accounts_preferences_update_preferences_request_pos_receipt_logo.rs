pub use crate::prelude::*;

/// Logo printed at the top of the receipt. Its fields merge with the saved logo. Pass `null` to print no logo.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct UpdatePreferencesRequestPosReceiptLogo {
    /// File ID of a PNG or JPEG of at most 5 MB, prefixed `file_`. Upload it with [Create File](/api-reference/files/create-file). Pass `null` to print the account logo.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub file_id: Option<String>,
    /// Size of the printed logo.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub size: Option<UpdatePreferencesRequestPosReceiptLogoSize>,
    /// Black and white conversion of the logo.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub style: Option<UpdatePreferencesRequestPosReceiptLogoStyle>,
}

impl UpdatePreferencesRequestPosReceiptLogo {
    pub fn builder() -> UpdatePreferencesRequestPosReceiptLogoBuilder {
        <UpdatePreferencesRequestPosReceiptLogoBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct UpdatePreferencesRequestPosReceiptLogoBuilder {
    file_id: Option<String>,
    size: Option<UpdatePreferencesRequestPosReceiptLogoSize>,
    style: Option<UpdatePreferencesRequestPosReceiptLogoStyle>,
}

impl UpdatePreferencesRequestPosReceiptLogoBuilder {
    pub fn file_id(mut self, value: impl Into<String>) -> Self {
        self.file_id = Some(value.into());
        self
    }

    pub fn size(mut self, value: UpdatePreferencesRequestPosReceiptLogoSize) -> Self {
        self.size = Some(value);
        self
    }

    pub fn style(mut self, value: UpdatePreferencesRequestPosReceiptLogoStyle) -> Self {
        self.style = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`UpdatePreferencesRequestPosReceiptLogo`].
    pub fn build(self) -> Result<UpdatePreferencesRequestPosReceiptLogo, BuildError> {
        Ok(UpdatePreferencesRequestPosReceiptLogo {
            file_id: self.file_id,
            size: self.size,
            style: self.style,
        })
    }
}
