pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct UpdateMembershipsRequest {
    /// Number of days between recurring charges, applied to every recurring variant so future renewals use the same cadence. Sets the current period end to the current period start plus this value; when the value is a multiple of 30 or is 365, a membership that renews on a fixed day of the month (for example, after `current_period_end` was set) ends on that day instead. The new period end must remain in the future. Only for active, trialing, or past-due memberships billed automatically by Whop; invoice, externally billed, and canceling memberships are not supported. Existing non-daily memberships cannot be changed to daily billing. Cannot be combined with other fields.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub billing_period_days: Option<i64>,
    /// Set to `true` to end access at the end of the billing period. Past-due memberships end immediately. Set to `false` with `member:manage` to undo a period-end cancellation. This keeps any separate `cancels_at` date.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cancel_at_period_end: Option<bool>,
    /// The date after which the membership stops renewing, as an ISO 8601 timestamp. Renewals due before it still charge, and the membership cancels at the first renewal on or after it. It must be in the future. Pass `null` to remove the date. Only for active, trialing, or past-due renewing memberships billed by Whop that are not already canceling at period end. Canceling at period end later ends the membership sooner and keeps the date, which applies again if that cancellation is reversed. Requires the `member:manage` permission. Cannot be combined with `cancel_at_period_end`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cancels_at: Option<DateTime<FixedOffset>>,
    /// When the next renewal charges, as an ISO 8601 timestamp. A date without a time means midnight UTC. It must fall after today in UTC. Later renewals follow on from this date. Automatic renewals on a variant billed every 30, 60, 90 … 360 or 365 days stay on this day of the month, in UTC. When a month is shorter, they fall on its last day. Only for active or trialing renewing memberships billed by Whop whose payments are not paused. Can be combined only with `renewal_price`.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    #[serde(with = "crate::core::flexible_datetime::offset::option")]
    pub current_period_end: Option<DateTime<FixedOffset>>,
    /// Key-value pairs to merge into the membership's metadata. Pass an empty object to clear it. Keys that Whop manages can't be added or changed.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub metadata: Option<HashMap<String, serde_json::Value>>,
    /// The ID of a payment method the customer has saved with your account. Future renewals charge it, and an open past-due payment is retried on it right away. Requires the `member:payment_methods:manage` permission.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub payment_method_id: Option<String>,
    /// The amount future renewals charge, in the membership's renewal currency. It can only lower the current renewal price. Moves only this membership to the new price and emails the customer the change. Only for active or trialing renewing memberships billed by Whop whose payments are not paused. Can be combined only with `current_period_end`.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers::option")]
    pub renewal_price: Option<f64>,
    /// The ID of the variant to switch to at renewal, prefixed `plan_`. It must use the same currency and billing period. Pass `null` to clear the change. Send this field by itself. Requires the member:manage permission.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub scheduled_variant_id: Option<String>,
}

impl UpdateMembershipsRequest {
    pub fn builder() -> UpdateMembershipsRequestBuilder {
        <UpdateMembershipsRequestBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct UpdateMembershipsRequestBuilder {
    billing_period_days: Option<i64>,
    cancel_at_period_end: Option<bool>,
    cancels_at: Option<DateTime<FixedOffset>>,
    current_period_end: Option<DateTime<FixedOffset>>,
    metadata: Option<HashMap<String, serde_json::Value>>,
    payment_method_id: Option<String>,
    renewal_price: Option<f64>,
    scheduled_variant_id: Option<String>,
}

impl UpdateMembershipsRequestBuilder {
    pub fn billing_period_days(mut self, value: i64) -> Self {
        self.billing_period_days = Some(value);
        self
    }

    pub fn cancel_at_period_end(mut self, value: bool) -> Self {
        self.cancel_at_period_end = Some(value);
        self
    }

    pub fn cancels_at(mut self, value: DateTime<FixedOffset>) -> Self {
        self.cancels_at = Some(value);
        self
    }

    pub fn current_period_end(mut self, value: DateTime<FixedOffset>) -> Self {
        self.current_period_end = Some(value);
        self
    }

    pub fn metadata(mut self, value: HashMap<String, serde_json::Value>) -> Self {
        self.metadata = Some(value);
        self
    }

    pub fn payment_method_id(mut self, value: impl Into<String>) -> Self {
        self.payment_method_id = Some(value.into());
        self
    }

    pub fn renewal_price(mut self, value: f64) -> Self {
        self.renewal_price = Some(value);
        self
    }

    pub fn scheduled_variant_id(mut self, value: impl Into<String>) -> Self {
        self.scheduled_variant_id = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`UpdateMembershipsRequest`].
    pub fn build(self) -> Result<UpdateMembershipsRequest, BuildError> {
        Ok(UpdateMembershipsRequest {
            billing_period_days: self.billing_period_days,
            cancel_at_period_end: self.cancel_at_period_end,
            cancels_at: self.cancels_at,
            current_period_end: self.current_period_end,
            metadata: self.metadata,
            payment_method_id: self.payment_method_id,
            renewal_price: self.renewal_price,
            scheduled_variant_id: self.scheduled_variant_id,
        })
    }
}
