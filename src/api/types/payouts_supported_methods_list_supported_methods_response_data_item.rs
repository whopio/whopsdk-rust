pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct ListSupportedMethodsResponseDataItem {
    /// Category of the payout route that this method belongs to. Set only when `generic_only` is true and this country lists methods by payout route. `null` for every other method.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub category: Option<ListSupportedMethodsResponseDataItemCategory>,
    /// How funds are delivered, for example `bank_deposit`.
    pub delivery_type: ListSupportedMethodsResponseDataItemDeliveryType,
    /// Fee terms for payouts to this method: a percentage of the payout amount plus a fixed fee. The quotes carry the exact fee for a specific amount.
    #[serde(default)]
    pub fee_structure: ListSupportedMethodsResponseDataItemFeeStructure,
    /// Supported payout method icon URL.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub icon_url: Option<String>,
    /// Supported payout method ID.
    #[serde(default)]
    pub id: String,
    /// Supported payout method display name.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    pub object: ListSupportedMethodsResponseDataItemObject,
    /// The ID of the supported payout method that lists this one, such as the bank deposit method that lists a named bank. Show this method as a choice inside that method, not as a separate method. Null for every other method.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub parent_id: Option<String>,
    /// Fee and delivery estimates for the requested amount, one per destination currency. Null unless an amount was provided.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub quotes: Option<Vec<ListSupportedMethodsResponseDataItemQuotesItem>>,
    /// Payout rail that this method pays through, for example `ach`, `sepa`, `venmo` or `ethereum`. Set only when `generic_only` is true and this country lists methods by payout route. `null` for every other method.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub rail: Option<String>,
    /// Fields to collect before saving this supported payout method. Present only when supported_payout_method_id narrows the request to one method.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub required_fields: Option<Vec<ListSupportedMethodsResponseDataItemRequiredFieldsItem>>,
    #[serde(default)]
    pub supports_instant_delivery: bool,
    /// Whether the payer can add this method by logging in to PayPal through `POST /payouts/paypal_link_sessions`, which confirms the PayPal account is verified and owned by the payee. True only for the PayPal method.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub supports_paypal_login: Option<bool>,
    #[serde(default)]
    pub supports_standard_delivery: bool,
}

impl ListSupportedMethodsResponseDataItem {
    pub fn builder() -> ListSupportedMethodsResponseDataItemBuilder {
        <ListSupportedMethodsResponseDataItemBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct ListSupportedMethodsResponseDataItemBuilder {
    category: Option<ListSupportedMethodsResponseDataItemCategory>,
    delivery_type: Option<ListSupportedMethodsResponseDataItemDeliveryType>,
    fee_structure: Option<ListSupportedMethodsResponseDataItemFeeStructure>,
    icon_url: Option<String>,
    id: Option<String>,
    name: Option<String>,
    object: Option<ListSupportedMethodsResponseDataItemObject>,
    parent_id: Option<String>,
    quotes: Option<Vec<ListSupportedMethodsResponseDataItemQuotesItem>>,
    rail: Option<String>,
    required_fields: Option<Vec<ListSupportedMethodsResponseDataItemRequiredFieldsItem>>,
    supports_instant_delivery: Option<bool>,
    supports_paypal_login: Option<bool>,
    supports_standard_delivery: Option<bool>,
}

impl ListSupportedMethodsResponseDataItemBuilder {
    pub fn category(mut self, value: ListSupportedMethodsResponseDataItemCategory) -> Self {
        self.category = Some(value);
        self
    }

    pub fn delivery_type(
        mut self,
        value: ListSupportedMethodsResponseDataItemDeliveryType,
    ) -> Self {
        self.delivery_type = Some(value);
        self
    }

    pub fn fee_structure(
        mut self,
        value: ListSupportedMethodsResponseDataItemFeeStructure,
    ) -> Self {
        self.fee_structure = Some(value);
        self
    }

    pub fn icon_url(mut self, value: impl Into<String>) -> Self {
        self.icon_url = Some(value.into());
        self
    }

    pub fn id(mut self, value: impl Into<String>) -> Self {
        self.id = Some(value.into());
        self
    }

    pub fn name(mut self, value: impl Into<String>) -> Self {
        self.name = Some(value.into());
        self
    }

    pub fn object(mut self, value: ListSupportedMethodsResponseDataItemObject) -> Self {
        self.object = Some(value);
        self
    }

    pub fn parent_id(mut self, value: impl Into<String>) -> Self {
        self.parent_id = Some(value.into());
        self
    }

    pub fn quotes(mut self, value: Vec<ListSupportedMethodsResponseDataItemQuotesItem>) -> Self {
        self.quotes = Some(value);
        self
    }

    pub fn rail(mut self, value: impl Into<String>) -> Self {
        self.rail = Some(value.into());
        self
    }

    pub fn required_fields(
        mut self,
        value: Vec<ListSupportedMethodsResponseDataItemRequiredFieldsItem>,
    ) -> Self {
        self.required_fields = Some(value);
        self
    }

    pub fn supports_instant_delivery(mut self, value: bool) -> Self {
        self.supports_instant_delivery = Some(value);
        self
    }

    pub fn supports_paypal_login(mut self, value: bool) -> Self {
        self.supports_paypal_login = Some(value);
        self
    }

    pub fn supports_standard_delivery(mut self, value: bool) -> Self {
        self.supports_standard_delivery = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`ListSupportedMethodsResponseDataItem`].
    /// This method will fail if any of the following fields are not set:
    /// - [`delivery_type`](ListSupportedMethodsResponseDataItemBuilder::delivery_type)
    /// - [`fee_structure`](ListSupportedMethodsResponseDataItemBuilder::fee_structure)
    /// - [`id`](ListSupportedMethodsResponseDataItemBuilder::id)
    /// - [`object`](ListSupportedMethodsResponseDataItemBuilder::object)
    /// - [`supports_instant_delivery`](ListSupportedMethodsResponseDataItemBuilder::supports_instant_delivery)
    /// - [`supports_standard_delivery`](ListSupportedMethodsResponseDataItemBuilder::supports_standard_delivery)
    pub fn build(self) -> Result<ListSupportedMethodsResponseDataItem, BuildError> {
        Ok(ListSupportedMethodsResponseDataItem {
            category: self.category,
            delivery_type: self
                .delivery_type
                .ok_or_else(|| BuildError::missing_field("delivery_type"))?,
            fee_structure: self
                .fee_structure
                .ok_or_else(|| BuildError::missing_field("fee_structure"))?,
            icon_url: self.icon_url,
            id: self.id.ok_or_else(|| BuildError::missing_field("id"))?,
            name: self.name,
            object: self
                .object
                .ok_or_else(|| BuildError::missing_field("object"))?,
            parent_id: self.parent_id,
            quotes: self.quotes,
            rail: self.rail,
            required_fields: self.required_fields,
            supports_instant_delivery: self
                .supports_instant_delivery
                .ok_or_else(|| BuildError::missing_field("supports_instant_delivery"))?,
            supports_paypal_login: self.supports_paypal_login,
            supports_standard_delivery: self
                .supports_standard_delivery
                .ok_or_else(|| BuildError::missing_field("supports_standard_delivery"))?,
        })
    }
}
