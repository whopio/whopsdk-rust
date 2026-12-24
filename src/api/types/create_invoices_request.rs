pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct CreateInvoicesRequest {
    /// The issuing account.
    #[serde(default)]
    pub account_id: String,
    /// Name that overrides the member's name on this invoice. It shows under Bill to on the invoice and its PDF. It does not change the member or their other invoices. Renewal invoices for the same subscription keep it. Whop removes spaces at the start and end. `null` or a blank string removes the override. You can change it on `draft`, `open`, and `uncollectible` invoices.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub bill_to_name: Option<String>,
    /// Create a billing address linked to this member.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub billing_address: Option<CreateInvoicesRequestBillingAddress>,
    /// The buyer's adjustable fee in percentage points, with at most two decimal places: `0` for none, or between 5 and 100. The account keeps it, and Whop waives its take rate on the invoice.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers::option")]
    pub buyer_fee_percentage: Option<f64>,
    /// When true, the customer pays only each item's initial fee now, and their payment method is first charged the renewal price at `subscription_starts_at`. The membership is `scheduled` and has no access until then. Needs `subscription_starts_at`, items that all renew, no split pay, and renewals that charge the payment method. With nothing due now, it also needs `payment_method_id`. Defaults to `false`. Can be updated on drafts.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub charge_at_subscription_start: Option<bool>,
    /// The contact name when creating an email-only member.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub customer_name: Option<String>,
    /// An amount taken off the invoice's items, in their currency. The items share it by what each has left after its own `discount_amount`, and the buyer fee is charged on what is left. It can't be more than the items come to after their own discounts. What is left must be 0, or at least $1.00 in the invoice's currency. It applies to this invoice only, never to renewals. `null` or `0` removes it. Can be updated on drafts. Above 0, requires plan:create. So does keeping it while items are added, removed or come to less, or while the first charge moves, unless the request removes it.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub discount_amount: Option<f64>,
    /// When payment is due, as an ISO 8601 timestamp.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub due_at: Option<DateTime<FixedOffset>>,
    /// Resolve or create the member for this email, creating a Whop user when none exists. Mutually exclusive with member_id.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub email_address: Option<String>,
    /// The variants being invoiced, all in the same currency. Each variant may appear once. Use quantity for multiple units. A recurring variant must belong to a product. Its first invoice charges `initial_price` plus `renewal_price`. Later invoices charge only `renewal_price`. When the variant has `trial_period_days`, the first invoice charges only `initial_price`. Paying it starts the trial, and the first renewal is billed when the trial ends. A customer who already had a subscription to the variant gets no trial, so paying starts a paid billing period immediately. Renewal invoices never start a trial. When the trial leaves nothing due, issuing or sending needs a `payment_method_id` or the `send_invoice` collection method. The subscription uses the `collection_method` the invoice was sent or issued with. A finite payment count includes the first paid invoice. With several items, every item that has a product must be a regular product, and all items need compatible payment, tax, access, and trial settings.
    #[serde(default)]
    pub items: Vec<CreateInvoicesRequestItemsItem>,
    /// An address associated with the member. Mutually exclusive with billing_address.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub mailing_address_id: Option<String>,
    /// The billed customer, a member of the account, prefixed `mber_`. It can't change once the draft is created. Changing email recipients does not change this buyer.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub member_id: Option<String>,
    /// A note to the customer, shown on the invoice email, PDF, and checkout page with its line breaks kept. Trimmed; `null` or blank clears it. Can be updated on draft, open, or uncollectible invoices.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub memo: Option<String>,
    /// Up to 50 caller-owned string key/value pairs. An update replaces all of the pairs, and an empty object clears them. The `invoice_memo` key is reserved and ignored. Set `memo` instead. Can be updated on draft, open, or uncollectible invoices. Keys that Whop manages can't be added or changed.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub metadata: Option<HashMap<String, String>>,
    /// The payment methods the customer can choose from when paying through the invoice's checkout link, in the shape a variant or checkout configuration takes. It takes precedence over the invoice's variants and the account, and changes neither. Send both lists. `null` uses its variants' payment methods. Can be updated on drafts.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub payment_method_configuration: Option<CreateInvoicesRequestPaymentMethodConfiguration>,
    /// A saved payment method belonging to the member, prefixed `payt_`. Sending or issuing the invoice charges this method at the `charge_at` passed to that call, otherwise on `due_at`, or right away when there is no `due_at` or it has passed. Sending also emails the invoice now when the charge is later; issuing does not. Setting it needs `payment:charge`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub payment_method_id: Option<String>,
    /// Email addresses saved for invoice delivery, independent of the billed customer. Saving them sends no email. Defaults to the customer email when omitted on create. Can be updated on draft, open, or uncollectible invoices.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub recipient_emails: Option<Vec<String>>,
    /// Whether past due reminders are on for this invoice. Defaults to `true`. Set it to `false` to stop them, including ones already scheduled. Reminders go out only while this and the account's `invoice_reminder_emails` preference are both `true`. The invoice itself is still sent. Can be updated on draft, open, or uncollectible invoices.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reminders_enabled: Option<bool>,
    /// When the first billing period of the invoice's recurring items starts, as an ISO 8601 timestamp in the future. Renewals count from this moment. `null` starts the period when the invoice is paid. Needs a recurring item. Can be updated on drafts. A start date replaces a variant's free trial, and the invoice bills the full price. With `charge_at_subscription_start`, the subscription, its first renewal charge and its access begin at this moment instead.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub subscription_starts_at: Option<DateTime<FixedOffset>>,
    /// The IANA time zone for the dates on the invoice's email and PDF. Set it so the due date reads as the day you picked. When omitted, a new invoice uses the time zone Whop has for the user creating it, else UTC. Can be updated on drafts.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub time_zone: Option<String>,
}

impl CreateInvoicesRequest {
    pub fn builder() -> CreateInvoicesRequestBuilder {
        <CreateInvoicesRequestBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct CreateInvoicesRequestBuilder {
    account_id: Option<String>,
    bill_to_name: Option<String>,
    billing_address: Option<CreateInvoicesRequestBillingAddress>,
    buyer_fee_percentage: Option<f64>,
    charge_at_subscription_start: Option<bool>,
    customer_name: Option<String>,
    discount_amount: Option<f64>,
    due_at: Option<DateTime<FixedOffset>>,
    email_address: Option<String>,
    items: Option<Vec<CreateInvoicesRequestItemsItem>>,
    mailing_address_id: Option<String>,
    member_id: Option<String>,
    memo: Option<String>,
    metadata: Option<HashMap<String, String>>,
    payment_method_configuration: Option<CreateInvoicesRequestPaymentMethodConfiguration>,
    payment_method_id: Option<String>,
    recipient_emails: Option<Vec<String>>,
    reminders_enabled: Option<bool>,
    subscription_starts_at: Option<DateTime<FixedOffset>>,
    time_zone: Option<String>,
}

impl CreateInvoicesRequestBuilder {
    pub fn account_id(mut self, value: impl Into<String>) -> Self {
        self.account_id = Some(value.into());
        self
    }

    pub fn bill_to_name(mut self, value: impl Into<String>) -> Self {
        self.bill_to_name = Some(value.into());
        self
    }

    pub fn billing_address(mut self, value: CreateInvoicesRequestBillingAddress) -> Self {
        self.billing_address = Some(value);
        self
    }

    pub fn buyer_fee_percentage(mut self, value: f64) -> Self {
        self.buyer_fee_percentage = Some(value);
        self
    }

    pub fn charge_at_subscription_start(mut self, value: bool) -> Self {
        self.charge_at_subscription_start = Some(value);
        self
    }

    pub fn customer_name(mut self, value: impl Into<String>) -> Self {
        self.customer_name = Some(value.into());
        self
    }

    pub fn discount_amount(mut self, value: f64) -> Self {
        self.discount_amount = Some(value);
        self
    }

    pub fn due_at(mut self, value: DateTime<FixedOffset>) -> Self {
        self.due_at = Some(value);
        self
    }

    pub fn email_address(mut self, value: impl Into<String>) -> Self {
        self.email_address = Some(value.into());
        self
    }

    pub fn items(mut self, value: Vec<CreateInvoicesRequestItemsItem>) -> Self {
        self.items = Some(value);
        self
    }

    pub fn mailing_address_id(mut self, value: impl Into<String>) -> Self {
        self.mailing_address_id = Some(value.into());
        self
    }

    pub fn member_id(mut self, value: impl Into<String>) -> Self {
        self.member_id = Some(value.into());
        self
    }

    pub fn memo(mut self, value: impl Into<String>) -> Self {
        self.memo = Some(value.into());
        self
    }

    pub fn metadata(mut self, value: HashMap<String, String>) -> Self {
        self.metadata = Some(value);
        self
    }

    pub fn payment_method_configuration(
        mut self,
        value: CreateInvoicesRequestPaymentMethodConfiguration,
    ) -> Self {
        self.payment_method_configuration = Some(value);
        self
    }

    pub fn payment_method_id(mut self, value: impl Into<String>) -> Self {
        self.payment_method_id = Some(value.into());
        self
    }

    pub fn recipient_emails(mut self, value: Vec<String>) -> Self {
        self.recipient_emails = Some(value);
        self
    }

    pub fn reminders_enabled(mut self, value: bool) -> Self {
        self.reminders_enabled = Some(value);
        self
    }

    pub fn subscription_starts_at(mut self, value: DateTime<FixedOffset>) -> Self {
        self.subscription_starts_at = Some(value);
        self
    }

    pub fn time_zone(mut self, value: impl Into<String>) -> Self {
        self.time_zone = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`CreateInvoicesRequest`].
    /// This method will fail if any of the following fields are not set:
    /// - [`account_id`](CreateInvoicesRequestBuilder::account_id)
    /// - [`items`](CreateInvoicesRequestBuilder::items)
    pub fn build(self) -> Result<CreateInvoicesRequest, BuildError> {
        Ok(CreateInvoicesRequest {
            account_id: self
                .account_id
                .ok_or_else(|| BuildError::missing_field("account_id"))?,
            bill_to_name: self.bill_to_name,
            billing_address: self.billing_address,
            buyer_fee_percentage: self.buyer_fee_percentage,
            charge_at_subscription_start: self.charge_at_subscription_start,
            customer_name: self.customer_name,
            discount_amount: self.discount_amount,
            due_at: self.due_at,
            email_address: self.email_address,
            items: self
                .items
                .ok_or_else(|| BuildError::missing_field("items"))?,
            mailing_address_id: self.mailing_address_id,
            member_id: self.member_id,
            memo: self.memo,
            metadata: self.metadata,
            payment_method_configuration: self.payment_method_configuration,
            payment_method_id: self.payment_method_id,
            recipient_emails: self.recipient_emails,
            reminders_enabled: self.reminders_enabled,
            subscription_starts_at: self.subscription_starts_at,
            time_zone: self.time_zone,
        })
    }
}
