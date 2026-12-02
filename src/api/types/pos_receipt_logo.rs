pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct PosReceiptLogo {
    /// File ID of the uploaded logo, prefixed `file_`. `null` when the receipt prints the account logo.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub file_id: Option<String>,
    /// Link to download the uploaded logo. `null` when the receipt prints the account logo.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub file_url: Option<String>,
    /// Size of the printed logo.
    pub size: PosReceiptLogoSize,
    /// Black and white conversion of the logo. `shaded` keeps gray tones as dots. `sharp` prints each pixel black or white.
    pub style: PosReceiptLogoStyle,
}

impl PosReceiptLogo {
    pub fn builder() -> PosReceiptLogoBuilder {
        <PosReceiptLogoBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct PosReceiptLogoBuilder {
    file_id: Option<String>,
    file_url: Option<String>,
    size: Option<PosReceiptLogoSize>,
    style: Option<PosReceiptLogoStyle>,
}

impl PosReceiptLogoBuilder {
    pub fn file_id(mut self, value: impl Into<String>) -> Self {
        self.file_id = Some(value.into());
        self
    }

    pub fn file_url(mut self, value: impl Into<String>) -> Self {
        self.file_url = Some(value.into());
        self
    }

    pub fn size(mut self, value: PosReceiptLogoSize) -> Self {
        self.size = Some(value);
        self
    }

    pub fn style(mut self, value: PosReceiptLogoStyle) -> Self {
        self.style = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`PosReceiptLogo`].
    /// This method will fail if any of the following fields are not set:
    /// - [`size`](PosReceiptLogoBuilder::size)
    /// - [`style`](PosReceiptLogoBuilder::style)
    pub fn build(self) -> Result<PosReceiptLogo, BuildError> {
        Ok(PosReceiptLogo {
            file_id: self.file_id,
            file_url: self.file_url,
            size: self.size.ok_or_else(|| BuildError::missing_field("size"))?,
            style: self
                .style
                .ok_or_else(|| BuildError::missing_field("style"))?,
        })
    }
}
