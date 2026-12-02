pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct PosReceiptPreferences {
    /// Message printed at the bottom of the receipt, up to 300 characters. An empty string prints no message.
    #[serde(default)]
    pub footer_message: String,
    /// Message printed under the business name, up to 120 characters. An empty string prints no message.
    #[serde(default)]
    pub header_message: String,
    /// Logo printed at the top of the receipt. `null` when the receipt prints no logo.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub logo: Option<PosReceiptLogo>,
    /// Width of the receipt paper. `null` when each register uses the width of its own printer.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub paper_width: Option<PosReceiptPreferencesPaperWidth>,
    /// Whether each register prints a receipt when a sale completes. `false` by default.
    #[serde(default)]
    pub print_after_sales: bool,
    #[serde(default)]
    pub qr_codes: Vec<PosReceiptQrCode>,
    /// Return policy printed at the bottom of the receipt, up to 500 characters. An empty string prints no policy.
    #[serde(default)]
    pub return_policy: String,
    /// Whether the receipt prints the business address. `false` by default.
    #[serde(default)]
    pub show_address: bool,
}

impl PosReceiptPreferences {
    pub fn builder() -> PosReceiptPreferencesBuilder {
        <PosReceiptPreferencesBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct PosReceiptPreferencesBuilder {
    footer_message: Option<String>,
    header_message: Option<String>,
    logo: Option<PosReceiptLogo>,
    paper_width: Option<PosReceiptPreferencesPaperWidth>,
    print_after_sales: Option<bool>,
    qr_codes: Option<Vec<PosReceiptQrCode>>,
    return_policy: Option<String>,
    show_address: Option<bool>,
}

impl PosReceiptPreferencesBuilder {
    pub fn footer_message(mut self, value: impl Into<String>) -> Self {
        self.footer_message = Some(value.into());
        self
    }

    pub fn header_message(mut self, value: impl Into<String>) -> Self {
        self.header_message = Some(value.into());
        self
    }

    pub fn logo(mut self, value: PosReceiptLogo) -> Self {
        self.logo = Some(value);
        self
    }

    pub fn paper_width(mut self, value: PosReceiptPreferencesPaperWidth) -> Self {
        self.paper_width = Some(value);
        self
    }

    pub fn print_after_sales(mut self, value: bool) -> Self {
        self.print_after_sales = Some(value);
        self
    }

    pub fn qr_codes(mut self, value: Vec<PosReceiptQrCode>) -> Self {
        self.qr_codes = Some(value);
        self
    }

    pub fn return_policy(mut self, value: impl Into<String>) -> Self {
        self.return_policy = Some(value.into());
        self
    }

    pub fn show_address(mut self, value: bool) -> Self {
        self.show_address = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`PosReceiptPreferences`].
    /// This method will fail if any of the following fields are not set:
    /// - [`footer_message`](PosReceiptPreferencesBuilder::footer_message)
    /// - [`header_message`](PosReceiptPreferencesBuilder::header_message)
    /// - [`print_after_sales`](PosReceiptPreferencesBuilder::print_after_sales)
    /// - [`qr_codes`](PosReceiptPreferencesBuilder::qr_codes)
    /// - [`return_policy`](PosReceiptPreferencesBuilder::return_policy)
    /// - [`show_address`](PosReceiptPreferencesBuilder::show_address)
    pub fn build(self) -> Result<PosReceiptPreferences, BuildError> {
        Ok(PosReceiptPreferences {
            footer_message: self
                .footer_message
                .ok_or_else(|| BuildError::missing_field("footer_message"))?,
            header_message: self
                .header_message
                .ok_or_else(|| BuildError::missing_field("header_message"))?,
            logo: self.logo,
            paper_width: self.paper_width,
            print_after_sales: self
                .print_after_sales
                .ok_or_else(|| BuildError::missing_field("print_after_sales"))?,
            qr_codes: self
                .qr_codes
                .ok_or_else(|| BuildError::missing_field("qr_codes"))?,
            return_policy: self
                .return_policy
                .ok_or_else(|| BuildError::missing_field("return_policy"))?,
            show_address: self
                .show_address
                .ok_or_else(|| BuildError::missing_field("show_address"))?,
        })
    }
}
