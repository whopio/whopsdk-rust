pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct CreateDirectSetupIntentRequest {
    /// The account the card is saved for, prefixed `biz_`.
    #[serde(default)]
    pub account_id: String,
    /// The buyer's billing details.
    #[serde(default)]
    pub billing_details: CreateDirectRequestBillingDetails2,
    /// The currency the card will be charged in, as a three-letter code. Defaults to usd.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub currency: Option<String>,
    /// The member the card belongs to, prefixed `mber_`. When omitted the buyer is resolved from `billing_details.email`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub member_id: Option<String>,
    /// Custom metadata to attach to the setup.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub metadata: Option<HashMap<String, Option<String>>>,
    /// The payment method to save, as the raw details the caller holds. Raw details are accepted only on the vault host, where Whop's vault tokenizes them in transit; the official SDKs route this operation there. Whop's own clients, which tokenize with the Basis Theory SDK, send the resulting token intent id to the regular host.
    pub payment_method: CreateDirectRequestPaymentMethod2,
    /// Where the buyer continues after completing an off-site step such as 3D Secure. An absolute https URL without credentials, at most 2,048 characters.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub return_url: Option<String>,
}

impl CreateDirectSetupIntentRequest {
    pub fn builder() -> CreateDirectSetupIntentRequestBuilder {
        <CreateDirectSetupIntentRequestBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct CreateDirectSetupIntentRequestBuilder {
    account_id: Option<String>,
    billing_details: Option<CreateDirectRequestBillingDetails2>,
    currency: Option<String>,
    member_id: Option<String>,
    metadata: Option<HashMap<String, Option<String>>>,
    payment_method: Option<CreateDirectRequestPaymentMethod2>,
    return_url: Option<String>,
}

impl CreateDirectSetupIntentRequestBuilder {
    pub fn account_id(mut self, value: impl Into<String>) -> Self {
        self.account_id = Some(value.into());
        self
    }

    pub fn billing_details(mut self, value: CreateDirectRequestBillingDetails2) -> Self {
        self.billing_details = Some(value);
        self
    }

    pub fn currency(mut self, value: impl Into<String>) -> Self {
        self.currency = Some(value.into());
        self
    }

    pub fn member_id(mut self, value: impl Into<String>) -> Self {
        self.member_id = Some(value.into());
        self
    }

    pub fn metadata(mut self, value: HashMap<String, Option<String>>) -> Self {
        self.metadata = Some(value);
        self
    }

    pub fn payment_method(mut self, value: CreateDirectRequestPaymentMethod2) -> Self {
        self.payment_method = Some(value);
        self
    }

    pub fn return_url(mut self, value: impl Into<String>) -> Self {
        self.return_url = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`CreateDirectSetupIntentRequest`].
    /// This method will fail if any of the following fields are not set:
    /// - [`account_id`](CreateDirectSetupIntentRequestBuilder::account_id)
    /// - [`billing_details`](CreateDirectSetupIntentRequestBuilder::billing_details)
    /// - [`payment_method`](CreateDirectSetupIntentRequestBuilder::payment_method)
    pub fn build(self) -> Result<CreateDirectSetupIntentRequest, BuildError> {
        Ok(CreateDirectSetupIntentRequest {
            account_id: self
                .account_id
                .ok_or_else(|| BuildError::missing_field("account_id"))?,
            billing_details: self
                .billing_details
                .ok_or_else(|| BuildError::missing_field("billing_details"))?,
            currency: self.currency,
            member_id: self.member_id,
            metadata: self.metadata,
            payment_method: self
                .payment_method
                .ok_or_else(|| BuildError::missing_field("payment_method"))?,
            return_url: self.return_url,
        })
    }
}
