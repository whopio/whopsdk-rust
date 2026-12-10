pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct MembershipCancelDiscount {
    /// The code that gives the discount. Send it as `promo_code` to `apply_promo_code` to apply the discount.
    #[serde(default)]
    pub code: String,
    /// How many upcoming payments the discount covers, starting with the next one. `null` when it covers every future payment.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub discounted_payments: Option<i64>,
    /// The renewal price for each payment that the discount covers.
    #[serde(default)]
    pub discounted_renewal_price: Money,
    /// The discount as a percentage, rounded to a whole number. For example, `40` is 40% off. `null` for a fixed-amount discount.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub percentage: Option<i64>,
    /// The promo code that gives the discount, prefixed `promo_`.
    #[serde(default)]
    pub promo_code_id: String,
    /// The renewal price before the discount.
    #[serde(default)]
    pub renewal_price: Money,
}

impl MembershipCancelDiscount {
    pub fn builder() -> MembershipCancelDiscountBuilder {
        <MembershipCancelDiscountBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct MembershipCancelDiscountBuilder {
    code: Option<String>,
    discounted_payments: Option<i64>,
    discounted_renewal_price: Option<Money>,
    percentage: Option<i64>,
    promo_code_id: Option<String>,
    renewal_price: Option<Money>,
}

impl MembershipCancelDiscountBuilder {
    pub fn code(mut self, value: impl Into<String>) -> Self {
        self.code = Some(value.into());
        self
    }

    pub fn discounted_payments(mut self, value: i64) -> Self {
        self.discounted_payments = Some(value);
        self
    }

    pub fn discounted_renewal_price(mut self, value: Money) -> Self {
        self.discounted_renewal_price = Some(value);
        self
    }

    pub fn percentage(mut self, value: i64) -> Self {
        self.percentage = Some(value);
        self
    }

    pub fn promo_code_id(mut self, value: impl Into<String>) -> Self {
        self.promo_code_id = Some(value.into());
        self
    }

    pub fn renewal_price(mut self, value: Money) -> Self {
        self.renewal_price = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`MembershipCancelDiscount`].
    /// This method will fail if any of the following fields are not set:
    /// - [`code`](MembershipCancelDiscountBuilder::code)
    /// - [`discounted_renewal_price`](MembershipCancelDiscountBuilder::discounted_renewal_price)
    /// - [`promo_code_id`](MembershipCancelDiscountBuilder::promo_code_id)
    /// - [`renewal_price`](MembershipCancelDiscountBuilder::renewal_price)
    pub fn build(self) -> Result<MembershipCancelDiscount, BuildError> {
        Ok(MembershipCancelDiscount {
            code: self.code.ok_or_else(|| BuildError::missing_field("code"))?,
            discounted_payments: self.discounted_payments,
            discounted_renewal_price: self
                .discounted_renewal_price
                .ok_or_else(|| BuildError::missing_field("discounted_renewal_price"))?,
            percentage: self.percentage,
            promo_code_id: self
                .promo_code_id
                .ok_or_else(|| BuildError::missing_field("promo_code_id"))?,
            renewal_price: self
                .renewal_price
                .ok_or_else(|| BuildError::missing_field("renewal_price"))?,
        })
    }
}
