pub use crate::prelude::*;

/// Receipt that every register of the account's point of sale prints. Requires the `company:manage_checkout` scope on your API key.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct UpdatePreferencesRequestPosReceipt {
    /// Message printed at the bottom of the receipt. Pass `null` or an empty string to print no message.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub footer_message: Option<String>,
    /// Message printed under the business name. Pass `null` or an empty string to print no message.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub header_message: Option<String>,
    /// Logo printed at the top of the receipt. Its fields merge with the saved logo. Pass `null` to print no logo.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub logo: Option<UpdatePreferencesRequestPosReceiptLogo>,
    /// Width of the receipt paper. Pass `null` to use the width of each register's printer.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub paper_width: Option<UpdatePreferencesRequestPosReceiptPaperWidth>,
    /// Whether each register prints a receipt when a sale completes.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub print_after_sales: Option<bool>,
    /// QR codes printed at the bottom of the receipt, in order. The list is replaced as a whole. Pass `null` or an empty list to print no codes.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub qr_codes: Option<Vec<UpdatePreferencesRequestPosReceiptQrCodesItem>>,
    /// Return policy printed at the bottom of the receipt. Pass `null` or an empty string to print no policy.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub return_policy: Option<String>,
    /// Whether the receipt prints the business address.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub show_address: Option<bool>,
}

impl UpdatePreferencesRequestPosReceipt {
    pub fn builder() -> UpdatePreferencesRequestPosReceiptBuilder {
        <UpdatePreferencesRequestPosReceiptBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct UpdatePreferencesRequestPosReceiptBuilder {
    footer_message: Option<String>,
    header_message: Option<String>,
    logo: Option<UpdatePreferencesRequestPosReceiptLogo>,
    paper_width: Option<UpdatePreferencesRequestPosReceiptPaperWidth>,
    print_after_sales: Option<bool>,
    qr_codes: Option<Vec<UpdatePreferencesRequestPosReceiptQrCodesItem>>,
    return_policy: Option<String>,
    show_address: Option<bool>,
}

impl UpdatePreferencesRequestPosReceiptBuilder {
    pub fn footer_message(mut self, value: impl Into<String>) -> Self {
        self.footer_message = Some(value.into());
        self
    }

    pub fn header_message(mut self, value: impl Into<String>) -> Self {
        self.header_message = Some(value.into());
        self
    }

    pub fn logo(mut self, value: UpdatePreferencesRequestPosReceiptLogo) -> Self {
        self.logo = Some(value);
        self
    }

    pub fn paper_width(mut self, value: UpdatePreferencesRequestPosReceiptPaperWidth) -> Self {
        self.paper_width = Some(value);
        self
    }

    pub fn print_after_sales(mut self, value: bool) -> Self {
        self.print_after_sales = Some(value);
        self
    }

    pub fn qr_codes(mut self, value: Vec<UpdatePreferencesRequestPosReceiptQrCodesItem>) -> Self {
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

    /// Consumes the builder and constructs a [`UpdatePreferencesRequestPosReceipt`].
    pub fn build(self) -> Result<UpdatePreferencesRequestPosReceipt, BuildError> {
        Ok(UpdatePreferencesRequestPosReceipt {
            footer_message: self.footer_message,
            header_message: self.header_message,
            logo: self.logo,
            paper_width: self.paper_width,
            print_after_sales: self.print_after_sales,
            qr_codes: self.qr_codes,
            return_policy: self.return_policy,
            show_address: self.show_address,
        })
    }
}
