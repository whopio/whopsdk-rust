pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
#[serde(untagged)]
pub enum ListEarningsResponseDataItemResource {
    OptionalListEarningsResponseDataItemResourceAlternativePaymentMethod(
        Option<ListEarningsResponseDataItemResourceAlternativePaymentMethod>,
    ),

    ListEarningsResponseDataItemResourceOne(ListEarningsResponseDataItemResourceOne),

    ListEarningsResponseDataItemResourceTwo(ListEarningsResponseDataItemResourceTwo),

    ListEarningsResponseDataItemResourceMerchantName(
        ListEarningsResponseDataItemResourceMerchantName,
    ),

    ListEarningsResponseDataItemResourceFour(ListEarningsResponseDataItemResourceFour),

    ListEarningsResponseDataItemResourceSlug(ListEarningsResponseDataItemResourceSlug),

    ListEarningsResponseDataItemResourceSix(ListEarningsResponseDataItemResourceSix),

    ListEarningsResponseDataItemResourceIncomeSource(
        ListEarningsResponseDataItemResourceIncomeSource,
    ),
}

impl ListEarningsResponseDataItemResource {
    pub fn is_optional_list_earnings_response_data_item_resource_alternative_payment_method(
        &self,
    ) -> bool {
        matches!(
            self,
            Self::OptionalListEarningsResponseDataItemResourceAlternativePaymentMethod(_)
        )
    }

    pub fn is_list_earnings_response_data_item_resource_one(&self) -> bool {
        matches!(self, Self::ListEarningsResponseDataItemResourceOne(_))
    }

    pub fn is_list_earnings_response_data_item_resource_two(&self) -> bool {
        matches!(self, Self::ListEarningsResponseDataItemResourceTwo(_))
    }

    pub fn is_list_earnings_response_data_item_resource_merchant_name(&self) -> bool {
        matches!(
            self,
            Self::ListEarningsResponseDataItemResourceMerchantName(_)
        )
    }

    pub fn is_list_earnings_response_data_item_resource_four(&self) -> bool {
        matches!(self, Self::ListEarningsResponseDataItemResourceFour(_))
    }

    pub fn is_list_earnings_response_data_item_resource_slug(&self) -> bool {
        matches!(self, Self::ListEarningsResponseDataItemResourceSlug(_))
    }

    pub fn is_list_earnings_response_data_item_resource_six(&self) -> bool {
        matches!(self, Self::ListEarningsResponseDataItemResourceSix(_))
    }

    pub fn is_list_earnings_response_data_item_resource_income_source(&self) -> bool {
        matches!(
            self,
            Self::ListEarningsResponseDataItemResourceIncomeSource(_)
        )
    }

    pub fn as_optional_list_earnings_response_data_item_resource_alternative_payment_method(
        &self,
    ) -> Option<&ListEarningsResponseDataItemResourceAlternativePaymentMethod> {
        match self {
            Self::OptionalListEarningsResponseDataItemResourceAlternativePaymentMethod(value) => {
                value.as_ref()
            }
            _ => None,
        }
    }

    pub fn into_optional_list_earnings_response_data_item_resource_alternative_payment_method(
        self,
    ) -> Option<ListEarningsResponseDataItemResourceAlternativePaymentMethod> {
        match self {
            Self::OptionalListEarningsResponseDataItemResourceAlternativePaymentMethod(value) => {
                value
            }
            _ => None,
        }
    }

    pub fn as_list_earnings_response_data_item_resource_one(
        &self,
    ) -> Option<&ListEarningsResponseDataItemResourceOne> {
        match self {
            Self::ListEarningsResponseDataItemResourceOne(value) => Some(value),
            _ => None,
        }
    }

    pub fn into_list_earnings_response_data_item_resource_one(
        self,
    ) -> Option<ListEarningsResponseDataItemResourceOne> {
        match self {
            Self::ListEarningsResponseDataItemResourceOne(value) => Some(value),
            _ => None,
        }
    }

    pub fn as_list_earnings_response_data_item_resource_two(
        &self,
    ) -> Option<&ListEarningsResponseDataItemResourceTwo> {
        match self {
            Self::ListEarningsResponseDataItemResourceTwo(value) => Some(value),
            _ => None,
        }
    }

    pub fn into_list_earnings_response_data_item_resource_two(
        self,
    ) -> Option<ListEarningsResponseDataItemResourceTwo> {
        match self {
            Self::ListEarningsResponseDataItemResourceTwo(value) => Some(value),
            _ => None,
        }
    }

    pub fn as_list_earnings_response_data_item_resource_merchant_name(
        &self,
    ) -> Option<&ListEarningsResponseDataItemResourceMerchantName> {
        match self {
            Self::ListEarningsResponseDataItemResourceMerchantName(value) => Some(value),
            _ => None,
        }
    }

    pub fn into_list_earnings_response_data_item_resource_merchant_name(
        self,
    ) -> Option<ListEarningsResponseDataItemResourceMerchantName> {
        match self {
            Self::ListEarningsResponseDataItemResourceMerchantName(value) => Some(value),
            _ => None,
        }
    }

    pub fn as_list_earnings_response_data_item_resource_four(
        &self,
    ) -> Option<&ListEarningsResponseDataItemResourceFour> {
        match self {
            Self::ListEarningsResponseDataItemResourceFour(value) => Some(value),
            _ => None,
        }
    }

    pub fn into_list_earnings_response_data_item_resource_four(
        self,
    ) -> Option<ListEarningsResponseDataItemResourceFour> {
        match self {
            Self::ListEarningsResponseDataItemResourceFour(value) => Some(value),
            _ => None,
        }
    }

    pub fn as_list_earnings_response_data_item_resource_slug(
        &self,
    ) -> Option<&ListEarningsResponseDataItemResourceSlug> {
        match self {
            Self::ListEarningsResponseDataItemResourceSlug(value) => Some(value),
            _ => None,
        }
    }

    pub fn into_list_earnings_response_data_item_resource_slug(
        self,
    ) -> Option<ListEarningsResponseDataItemResourceSlug> {
        match self {
            Self::ListEarningsResponseDataItemResourceSlug(value) => Some(value),
            _ => None,
        }
    }

    pub fn as_list_earnings_response_data_item_resource_six(
        &self,
    ) -> Option<&ListEarningsResponseDataItemResourceSix> {
        match self {
            Self::ListEarningsResponseDataItemResourceSix(value) => Some(value),
            _ => None,
        }
    }

    pub fn into_list_earnings_response_data_item_resource_six(
        self,
    ) -> Option<ListEarningsResponseDataItemResourceSix> {
        match self {
            Self::ListEarningsResponseDataItemResourceSix(value) => Some(value),
            _ => None,
        }
    }

    pub fn as_list_earnings_response_data_item_resource_income_source(
        &self,
    ) -> Option<&ListEarningsResponseDataItemResourceIncomeSource> {
        match self {
            Self::ListEarningsResponseDataItemResourceIncomeSource(value) => Some(value),
            _ => None,
        }
    }

    pub fn into_list_earnings_response_data_item_resource_income_source(
        self,
    ) -> Option<ListEarningsResponseDataItemResourceIncomeSource> {
        match self {
            Self::ListEarningsResponseDataItemResourceIncomeSource(value) => Some(value),
            _ => None,
        }
    }
}
