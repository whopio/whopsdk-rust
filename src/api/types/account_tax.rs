pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct AccountTax {
    /// The account's saved preference for offering optional buyer VAT/tax ID entry. Checkouts where Whop collects and remits tax offer entry automatically, regardless of this preference. Does not require a VAT ID to purchase. Set it with `collect_vat_id` on update.
    #[serde(default)]
    pub collect_buyer_tax_id: bool,
    #[serde(default)]
    pub collection_enabled_states: Vec<String>,
    /// Default tax code for the account's products. Set it with `product_tax_code_id` on update. `null` when the account has no default tax code.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub default_product_tax_code: Option<AccountDefaultProductTaxCode>,
    #[serde(default)]
    pub identifiers: Vec<AccountTaxRegistration>,
    /// How tax is applied to the account's prices: `inclusive` (tax included in the listed price) or `exclusive` (tax added on top). Defaults to `exclusive` when unset. Set it with `tax_type` on update. `null` when the account has no payment connection that supports a tax setting.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub price_behavior: Option<AccountTaxPriceBehavior>,
    /// Who calculates and remits tax for the account. `whop` means Whop calculates and remits. `self` means Whop calculates, and the account collects and remits. `none` means neither, and the account is responsible. New businesses start on `whop`, and new connected accounts start on `none`. Set it with `tax_remitted_by` on update. `null` means the account has no setting yet.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub remitted_by: Option<AccountTaxRemittedBy>,
    /// Whether the business confirmed it is registered for VAT, GST or a similar tax. `unanswered` until someone confirms, and again after a tax ID change contradicts the answer. `null` when the account has no payments setup.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub vat_registration_status: Option<AccountTaxVatRegistrationStatus>,
}

impl AccountTax {
    pub fn builder() -> AccountTaxBuilder {
        <AccountTaxBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct AccountTaxBuilder {
    collect_buyer_tax_id: Option<bool>,
    collection_enabled_states: Option<Vec<String>>,
    default_product_tax_code: Option<AccountDefaultProductTaxCode>,
    identifiers: Option<Vec<AccountTaxRegistration>>,
    price_behavior: Option<AccountTaxPriceBehavior>,
    remitted_by: Option<AccountTaxRemittedBy>,
    vat_registration_status: Option<AccountTaxVatRegistrationStatus>,
}

impl AccountTaxBuilder {
    pub fn collect_buyer_tax_id(mut self, value: bool) -> Self {
        self.collect_buyer_tax_id = Some(value);
        self
    }

    pub fn collection_enabled_states(mut self, value: Vec<String>) -> Self {
        self.collection_enabled_states = Some(value);
        self
    }

    pub fn default_product_tax_code(mut self, value: AccountDefaultProductTaxCode) -> Self {
        self.default_product_tax_code = Some(value);
        self
    }

    pub fn identifiers(mut self, value: Vec<AccountTaxRegistration>) -> Self {
        self.identifiers = Some(value);
        self
    }

    pub fn price_behavior(mut self, value: AccountTaxPriceBehavior) -> Self {
        self.price_behavior = Some(value);
        self
    }

    pub fn remitted_by(mut self, value: AccountTaxRemittedBy) -> Self {
        self.remitted_by = Some(value);
        self
    }

    pub fn vat_registration_status(mut self, value: AccountTaxVatRegistrationStatus) -> Self {
        self.vat_registration_status = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`AccountTax`].
    /// This method will fail if any of the following fields are not set:
    /// - [`collect_buyer_tax_id`](AccountTaxBuilder::collect_buyer_tax_id)
    /// - [`collection_enabled_states`](AccountTaxBuilder::collection_enabled_states)
    /// - [`identifiers`](AccountTaxBuilder::identifiers)
    pub fn build(self) -> Result<AccountTax, BuildError> {
        Ok(AccountTax {
            collect_buyer_tax_id: self
                .collect_buyer_tax_id
                .ok_or_else(|| BuildError::missing_field("collect_buyer_tax_id"))?,
            collection_enabled_states: self
                .collection_enabled_states
                .ok_or_else(|| BuildError::missing_field("collection_enabled_states"))?,
            default_product_tax_code: self.default_product_tax_code,
            identifiers: self
                .identifiers
                .ok_or_else(|| BuildError::missing_field("identifiers"))?,
            price_behavior: self.price_behavior,
            remitted_by: self.remitted_by,
            vat_registration_status: self.vat_registration_status,
        })
    }
}
