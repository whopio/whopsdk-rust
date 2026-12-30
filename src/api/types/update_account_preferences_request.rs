pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct UpdateAccountPreferencesRequest {
    /// Opens an advertising certification application, keyed by certification type (`prescription_drug_ads`). Set the entry's `status` to `pending_information` to start, then answer the requested fields with `PATCH /verifications/{id}`. The application is approved when every field is answered. Only one application per type can be open at a time. Requires the `ad_campaign:create` scope on your API key.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ads_certifications: Option<HashMap<String, UpdatePreferencesRequestAdsCertificationsValue>>,
    /// How the account pays for Whop Ads spend. Requires `primary`; `backup` is optional and covers the charge when the primary fails. Requires the `ad_campaign:create` scope on your API key. Configuring a `card` requires a user token; account API keys can configure only `platform_balance` sources.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ads_payment_methods: Option<UpdatePreferencesRequestAdsPaymentMethods>,
    /// Lowercase ISO currency code, such as `usd` or `eur`, used to display ad spend and stats. Defaults to `usd`. Requires the `ad_campaign:create` scope on your API key.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ads_reporting_currency: Option<String>,
    /// IANA timezone (e.g. `America/New_York`) used to interpret campaign start/end times and to bucket reports. Cannot be cleared once set — pass a new value to change it. Requires the `ad_campaign:create` scope on your API key.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ads_scheduling_timezone: Option<String>,
    /// Connects or disconnects the Triple Whale integration, or changes the shop it reports to. Requires the `ad_campaign:create` scope on your API key. Connecting requires a `shop_domain` to report spend against.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ads_triple_whale_integration: Option<UpdatePreferencesRequestAdsTripleWhaleIntegration>,
    /// The account's affiliate program. Only the fields you send change, and fields left out keep their current values. To clear a field, set it to `null`. To turn affiliates on or off, set `global_affiliate_status` and `member_affiliate_status` on each product with `PATCH /products/{id}`. Requires the `affiliate:update` scope on your API key.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub affiliate_program: Option<UpdatePreferencesRequestAffiliateProgram>,
    /// Whether off-session charges, such as renewals, can use a saved card of a brand the account turned off. `false` by default. Checkouts still refuse that brand. Brands that Whop restricted for the account are always refused. Requires the `company:manage_checkout` scope on your API key.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub allow_disabled_card_brands_on_rebills: Option<bool>,
    /// Who pays Apple's 30% fee on one-time purchases made in the Whop iOS app. Set it to `company` to sell at the product's own price and pay the fee from the sale. Set it to `buyer` to add about 43% to the iOS price, so the buyer pays the fee. Requires the `company:update` scope on your API key.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub apple_iap_fee_payer: Option<UpdatePreferencesRequestAppleIapFeePayer>,
    /// Whether Whop emails members when their membership is canceled or terminated. Set it to `false` to stop these emails while keeping the account's other customer emails. Requires the `company:update` scope on your API key.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cancellation_emails: Option<bool>,
    /// The card image on the hosted card application of this account and its subaccounts, in place of the Whop Card, replaced as a whole. Pass a JSON object containing an `id` from [Create File](/api-reference/files/create-file). Use a PNG, JPEG or WebP of at most 5 MB. It is cropped to the card's 330:208 shape, so 1320 × 832 pixels fits best. Pass `null` to remove it, so the account shows its parent's image or the Whop Card. The account needs custom cards turned on by Whop first. Until then, setting an image is refused. Requires the `payout:account:update` scope on your API key.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub card_application_image: Option<UpdatePreferencesRequestCardApplicationImage>,
    /// Set it to `true` to turn on Tap to Pay for the account. Whop first checks the payment account that the account collects on, and returns an error when the account cannot take in-person payments. Sending `true` again refreshes a `pending` account. Setting it to `false` is not supported and returns a `400`. Requires the `payout:account:update` scope on your API key.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub card_present_enabled: Option<bool>,
    /// The card surcharge a point of sale adds to credit card payments, replaced as a whole. You can always turn it off. You can turn it on only when `card_surcharge.maximum_percentage` is not null. Requires the `company:update` scope on your API key.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub card_surcharge: Option<UpdatePreferencesRequestCardSurcharge>,
    /// Whether incoming funds are automatically moved to the account's cards balance. Requires a cards balance on the account and the `payout:account:update` scope on your API key.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cards_auto_top_up: Option<bool>,
    /// Whether Whop Card notifications reach this account's team. Set it to `false` to stop every card email and push notification for the account — application status, verification and action-required alerts, card-ready alerts, declines, large charges, and cashback summaries. Cardholder onboarding invitations still send, because they carry the only link an invited cardholder can onboard with. Requesting a card is rejected while notifications are off, since the request reaches nobody. Cards on personal accounts are unaffected. Requires a cards balance on the account and the `payout:account:update` scope on your API key.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cards_notifications: Option<bool>,
    /// Whether this account covers its subaccounts' negative balances. When a subaccount's balance is below zero (from refunds, disputes, or fees), the same amount in USD is held as a reserve on this account. The reserve is released back to this account when the subaccount's balance is back to zero. A reserve still held 180 days later is paid to the subaccount and never comes back to this account. The 180 days start when the subaccount went negative or when this was turned on, whichever is later. Once it is on, only Whop can turn it off. Only accounts with subaccounts can set it. Requires the `payout:account:update` scope on your API key.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub covers_subaccount_negative_balances: Option<bool>,
    /// Customer tracking settings for the hosted tracking page and Element, replaced as a whole: fields left out are reset to their defaults. Pass null to clear them, which turns tracking off. Requires the `company:manage_checkout` scope on your API key.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub customer_tracking: Option<UpdatePreferencesRequestCustomerTracking>,
    /// Whop refunds dispute alerts on payments under this amount in USD automatically, before they become chargebacks. A whole number of dollars, no lower than `dispute_alert_auto_refund_minimum_usd`. Returns a `403` when Whop has locked it. Requires the `payment:dispute` scope on your API key.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub dispute_alert_auto_refund_threshold_usd: Option<i64>,
    /// Whether Whop assembles and files the evidence response when this account's payments are disputed. Off by default; enabling it also opts the account into the success fee charged only on disputes it wins. Requires the `payment:dispute` scope on your API key.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub dispute_fighter_enabled: Option<bool>,
    /// The account's dispute insurance. Not available to all accounts yet. Requires the `payment:dispute` scope on your API key.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub dispute_insurance: Option<UpdatePreferencesRequestDisputeInsurance>,
    /// `false` stops renewing: Economic Intelligence stays on until the end of the current period, and the fee is charged until then. `true` keeps it renewing again before then, or turns it on like the `3_days` offer. Can't be combined with `economic_intelligence_duration_key`. Requires the `company:update` scope on your API key.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub economic_intelligence_auto_renew: Option<bool>,
    /// Turns on Economic Intelligence with the offer that has this `key` in `economic_intelligence_offers`, at that offer's fee. Only `3_days`, the auto-renew offer, is accepted. Any other key is rejected. Returns `403` for an account Economic Intelligence is not offered to. Requires the `company:update` scope on your API key.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub economic_intelligence_duration_key:
        Option<UpdatePreferencesRequestEconomicIntelligenceDurationKey>,
    /// Whether Whop emails members when a renewal payment fails or needs them to verify it. Set it to `false` to stop these emails while keeping the account's other customer emails. Subscriptions billed by invoice still get their invoice emails. Requires the `company:update` scope on your API key.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub failed_payment_emails: Option<bool>,
    /// Replaces the account's own cancel reasons, shown to members in this order when they cancel. Pass an option's `id` to keep it, for example when renaming it. Options without an `id` are added, and options left out are removed. Pass an empty array to go back to Whop's default reasons. Members who already picked an option keep the label they saw. Requires the `company:manage_checkout` scope on your API key.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub feedback_options: Option<Vec<UpdatePreferencesRequestFeedbackOptionsItem>>,
    /// How the account pays for handwritten cards, replaced as a whole.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub handwritten_cards_payment_method:
        Option<UpdatePreferencesRequestHandwrittenCardsPaymentMethod>,
    /// Whether Whop emails customers past due reminders for unpaid invoices. Set it to `false` to stop them, including ones already scheduled. The invoice itself is still sent. Requires the `company:update` scope on your API key.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub invoice_reminder_emails: Option<bool>,
    /// Set it to `account` to make the account the merchant of record. Only some business categories can switch. A subaccount can also switch when Whop has approved its platform. Its business category must not be prohibited. The business must be verified and registered in the United States. The switch cannot be undone. The response shows `pending` until approval. Checkout takes no payments until then. After the switch, the account accepts only card, Apple Pay, Google Pay, crypto and bank wire payments. The account is the merchant of record for card, Apple Pay and Google Pay payments. Whop stays the merchant of record for crypto and bank wire payments. PayPal, buy now pay later and local payment methods stop. Requires the `payout:account:update` scope on your API key.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub merchant_of_record: Option<UpdatePreferencesRequestMerchantOfRecord>,
    /// Whether this account's active payment rules apply to future off-session charges, including renewals. Off by default. Requires the payment:manage scope on your API key.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub off_session_payment_rules: Option<bool>,
    /// Receipt that every register of the account's point of sale prints. Requires the `company:manage_checkout` scope on your API key.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub pos_receipt: Option<UpdatePreferencesRequestPosReceipt>,
    /// Settle every new sale into this currency, regardless of the plan's currency or what the buyer paid in; sales converted this way carry an additional 0.5% FX fee. Pass `null` to go back to settling each sale in its plan's currency. Changing it never converts money already in your balances, and it can change at most once a day (see `preferred_settlement_currency_changeable_at`). Requires the `payout:account:update` scope on your API key.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub preferred_settlement_currency: Option<UpdatePreferencesRequestPreferredSettlementCurrency>,
    /// Whether Whop emails members the day before their membership renews or their free trial converts. Set it to `false` to stop that reminder. Members still get the reminders card networks require. Requires the `company:update` scope on your API key.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub renewal_reminder_emails: Option<bool>,
    /// Whether Whop emails customers after a purchase asking them to leave a review. Set it to `false` to stop these emails, including ones already scheduled. Requires the `company:update` scope on your API key.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub review_request_emails: Option<bool>,
    /// Whether Whop emails and notifies the teams of this account's subaccounts. Set it to `false` to stop Whop's emails, push, and in-app notifications to them. These include payout, verification, dispute, and card alerts about their accounts. Only accounts with subaccounts can set it. Requires the `company:update` scope on your API key.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub subaccount_notifications: Option<bool>,
    /// Whether this account's subaccounts are view-only for their own team members. Set it to `true` to refuse every change a subaccount's team tries to make while still letting them see what their role allows. Only accounts with subaccounts can set it. Requires the `company:update` scope on your API key.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub subaccount_team_view_only: Option<bool>,
    /// What happens to a subscription once every retry of a renewal payment has failed. `cancel` (the default) cancels it. `none` leaves it past due and keeps billing it each period; access follows the account's past-due access setting. Requires company:manage_checkout permission.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub subscription_failure_behavior: Option<UpdatePreferencesRequestSubscriptionFailureBehavior>,
}

impl UpdateAccountPreferencesRequest {
    pub fn builder() -> UpdateAccountPreferencesRequestBuilder {
        <UpdateAccountPreferencesRequestBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct UpdateAccountPreferencesRequestBuilder {
    ads_certifications: Option<HashMap<String, UpdatePreferencesRequestAdsCertificationsValue>>,
    ads_payment_methods: Option<UpdatePreferencesRequestAdsPaymentMethods>,
    ads_reporting_currency: Option<String>,
    ads_scheduling_timezone: Option<String>,
    ads_triple_whale_integration: Option<UpdatePreferencesRequestAdsTripleWhaleIntegration>,
    affiliate_program: Option<UpdatePreferencesRequestAffiliateProgram>,
    allow_disabled_card_brands_on_rebills: Option<bool>,
    apple_iap_fee_payer: Option<UpdatePreferencesRequestAppleIapFeePayer>,
    cancellation_emails: Option<bool>,
    card_application_image: Option<UpdatePreferencesRequestCardApplicationImage>,
    card_present_enabled: Option<bool>,
    card_surcharge: Option<UpdatePreferencesRequestCardSurcharge>,
    cards_auto_top_up: Option<bool>,
    cards_notifications: Option<bool>,
    covers_subaccount_negative_balances: Option<bool>,
    customer_tracking: Option<UpdatePreferencesRequestCustomerTracking>,
    dispute_alert_auto_refund_threshold_usd: Option<i64>,
    dispute_fighter_enabled: Option<bool>,
    dispute_insurance: Option<UpdatePreferencesRequestDisputeInsurance>,
    economic_intelligence_auto_renew: Option<bool>,
    economic_intelligence_duration_key:
        Option<UpdatePreferencesRequestEconomicIntelligenceDurationKey>,
    failed_payment_emails: Option<bool>,
    feedback_options: Option<Vec<UpdatePreferencesRequestFeedbackOptionsItem>>,
    handwritten_cards_payment_method: Option<UpdatePreferencesRequestHandwrittenCardsPaymentMethod>,
    invoice_reminder_emails: Option<bool>,
    merchant_of_record: Option<UpdatePreferencesRequestMerchantOfRecord>,
    off_session_payment_rules: Option<bool>,
    pos_receipt: Option<UpdatePreferencesRequestPosReceipt>,
    preferred_settlement_currency: Option<UpdatePreferencesRequestPreferredSettlementCurrency>,
    renewal_reminder_emails: Option<bool>,
    review_request_emails: Option<bool>,
    subaccount_notifications: Option<bool>,
    subaccount_team_view_only: Option<bool>,
    subscription_failure_behavior: Option<UpdatePreferencesRequestSubscriptionFailureBehavior>,
}

impl UpdateAccountPreferencesRequestBuilder {
    pub fn ads_certifications(
        mut self,
        value: HashMap<String, UpdatePreferencesRequestAdsCertificationsValue>,
    ) -> Self {
        self.ads_certifications = Some(value);
        self
    }

    pub fn ads_payment_methods(mut self, value: UpdatePreferencesRequestAdsPaymentMethods) -> Self {
        self.ads_payment_methods = Some(value);
        self
    }

    pub fn ads_reporting_currency(mut self, value: impl Into<String>) -> Self {
        self.ads_reporting_currency = Some(value.into());
        self
    }

    pub fn ads_scheduling_timezone(mut self, value: impl Into<String>) -> Self {
        self.ads_scheduling_timezone = Some(value.into());
        self
    }

    pub fn ads_triple_whale_integration(
        mut self,
        value: UpdatePreferencesRequestAdsTripleWhaleIntegration,
    ) -> Self {
        self.ads_triple_whale_integration = Some(value);
        self
    }

    pub fn affiliate_program(mut self, value: UpdatePreferencesRequestAffiliateProgram) -> Self {
        self.affiliate_program = Some(value);
        self
    }

    pub fn allow_disabled_card_brands_on_rebills(mut self, value: bool) -> Self {
        self.allow_disabled_card_brands_on_rebills = Some(value);
        self
    }

    pub fn apple_iap_fee_payer(mut self, value: UpdatePreferencesRequestAppleIapFeePayer) -> Self {
        self.apple_iap_fee_payer = Some(value);
        self
    }

    pub fn cancellation_emails(mut self, value: bool) -> Self {
        self.cancellation_emails = Some(value);
        self
    }

    pub fn card_application_image(
        mut self,
        value: UpdatePreferencesRequestCardApplicationImage,
    ) -> Self {
        self.card_application_image = Some(value);
        self
    }

    pub fn card_present_enabled(mut self, value: bool) -> Self {
        self.card_present_enabled = Some(value);
        self
    }

    pub fn card_surcharge(mut self, value: UpdatePreferencesRequestCardSurcharge) -> Self {
        self.card_surcharge = Some(value);
        self
    }

    pub fn cards_auto_top_up(mut self, value: bool) -> Self {
        self.cards_auto_top_up = Some(value);
        self
    }

    pub fn cards_notifications(mut self, value: bool) -> Self {
        self.cards_notifications = Some(value);
        self
    }

    pub fn covers_subaccount_negative_balances(mut self, value: bool) -> Self {
        self.covers_subaccount_negative_balances = Some(value);
        self
    }

    pub fn customer_tracking(mut self, value: UpdatePreferencesRequestCustomerTracking) -> Self {
        self.customer_tracking = Some(value);
        self
    }

    pub fn dispute_alert_auto_refund_threshold_usd(mut self, value: i64) -> Self {
        self.dispute_alert_auto_refund_threshold_usd = Some(value);
        self
    }

    pub fn dispute_fighter_enabled(mut self, value: bool) -> Self {
        self.dispute_fighter_enabled = Some(value);
        self
    }

    pub fn dispute_insurance(mut self, value: UpdatePreferencesRequestDisputeInsurance) -> Self {
        self.dispute_insurance = Some(value);
        self
    }

    pub fn economic_intelligence_auto_renew(mut self, value: bool) -> Self {
        self.economic_intelligence_auto_renew = Some(value);
        self
    }

    pub fn economic_intelligence_duration_key(
        mut self,
        value: UpdatePreferencesRequestEconomicIntelligenceDurationKey,
    ) -> Self {
        self.economic_intelligence_duration_key = Some(value);
        self
    }

    pub fn failed_payment_emails(mut self, value: bool) -> Self {
        self.failed_payment_emails = Some(value);
        self
    }

    pub fn feedback_options(
        mut self,
        value: Vec<UpdatePreferencesRequestFeedbackOptionsItem>,
    ) -> Self {
        self.feedback_options = Some(value);
        self
    }

    pub fn handwritten_cards_payment_method(
        mut self,
        value: UpdatePreferencesRequestHandwrittenCardsPaymentMethod,
    ) -> Self {
        self.handwritten_cards_payment_method = Some(value);
        self
    }

    pub fn invoice_reminder_emails(mut self, value: bool) -> Self {
        self.invoice_reminder_emails = Some(value);
        self
    }

    pub fn merchant_of_record(mut self, value: UpdatePreferencesRequestMerchantOfRecord) -> Self {
        self.merchant_of_record = Some(value);
        self
    }

    pub fn off_session_payment_rules(mut self, value: bool) -> Self {
        self.off_session_payment_rules = Some(value);
        self
    }

    pub fn pos_receipt(mut self, value: UpdatePreferencesRequestPosReceipt) -> Self {
        self.pos_receipt = Some(value);
        self
    }

    pub fn preferred_settlement_currency(
        mut self,
        value: UpdatePreferencesRequestPreferredSettlementCurrency,
    ) -> Self {
        self.preferred_settlement_currency = Some(value);
        self
    }

    pub fn renewal_reminder_emails(mut self, value: bool) -> Self {
        self.renewal_reminder_emails = Some(value);
        self
    }

    pub fn review_request_emails(mut self, value: bool) -> Self {
        self.review_request_emails = Some(value);
        self
    }

    pub fn subaccount_notifications(mut self, value: bool) -> Self {
        self.subaccount_notifications = Some(value);
        self
    }

    pub fn subaccount_team_view_only(mut self, value: bool) -> Self {
        self.subaccount_team_view_only = Some(value);
        self
    }

    pub fn subscription_failure_behavior(
        mut self,
        value: UpdatePreferencesRequestSubscriptionFailureBehavior,
    ) -> Self {
        self.subscription_failure_behavior = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`UpdateAccountPreferencesRequest`].
    pub fn build(self) -> Result<UpdateAccountPreferencesRequest, BuildError> {
        Ok(UpdateAccountPreferencesRequest {
            ads_certifications: self.ads_certifications,
            ads_payment_methods: self.ads_payment_methods,
            ads_reporting_currency: self.ads_reporting_currency,
            ads_scheduling_timezone: self.ads_scheduling_timezone,
            ads_triple_whale_integration: self.ads_triple_whale_integration,
            affiliate_program: self.affiliate_program,
            allow_disabled_card_brands_on_rebills: self.allow_disabled_card_brands_on_rebills,
            apple_iap_fee_payer: self.apple_iap_fee_payer,
            cancellation_emails: self.cancellation_emails,
            card_application_image: self.card_application_image,
            card_present_enabled: self.card_present_enabled,
            card_surcharge: self.card_surcharge,
            cards_auto_top_up: self.cards_auto_top_up,
            cards_notifications: self.cards_notifications,
            covers_subaccount_negative_balances: self.covers_subaccount_negative_balances,
            customer_tracking: self.customer_tracking,
            dispute_alert_auto_refund_threshold_usd: self.dispute_alert_auto_refund_threshold_usd,
            dispute_fighter_enabled: self.dispute_fighter_enabled,
            dispute_insurance: self.dispute_insurance,
            economic_intelligence_auto_renew: self.economic_intelligence_auto_renew,
            economic_intelligence_duration_key: self.economic_intelligence_duration_key,
            failed_payment_emails: self.failed_payment_emails,
            feedback_options: self.feedback_options,
            handwritten_cards_payment_method: self.handwritten_cards_payment_method,
            invoice_reminder_emails: self.invoice_reminder_emails,
            merchant_of_record: self.merchant_of_record,
            off_session_payment_rules: self.off_session_payment_rules,
            pos_receipt: self.pos_receipt,
            preferred_settlement_currency: self.preferred_settlement_currency,
            renewal_reminder_emails: self.renewal_reminder_emails,
            review_request_emails: self.review_request_emails,
            subaccount_notifications: self.subaccount_notifications,
            subaccount_team_view_only: self.subaccount_team_view_only,
            subscription_failure_behavior: self.subscription_failure_behavior,
        })
    }
}
