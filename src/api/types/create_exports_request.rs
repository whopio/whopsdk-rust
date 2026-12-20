pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct CreateExportsRequest {
    /// The account to export from, prefixed `biz_`. Defaults to the credential's account.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub account_id: Option<String>,
    /// Column keys to include. Empty means all columns for the resource.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub columns: Option<Vec<String>>,
    /// Resource-specific filters. For a native REST resource, such as `payouts`, `transfers`, or `products`, these are the query parameters of its list endpoint. For a dashboard table, they are the table's filters. For `members`, profile and spending filters search only the account's newest 90,000 member records, including drafts, as of the export request. For `tax_reports`, pass `document_type`, `from`, and `to`. Pass no other filters. `document_type` is `jurisdiction_report`, `transaction_report`, or `remittance_letter`. `jurisdiction_report` is a CSV of sales and tax totals for each tax jurisdiction. `transaction_report` is a CSV with one row for each sale, refund, or lost dispute and tax jurisdiction. `remittance_letter` is a PDF of the tax Whop collected and remits for the account. `from` and `to` are ISO 8601 timestamps or dates that cover at most 366 days. A date starts at midnight in `timezone`. A period with nothing to report completes with `download_url` set to `null`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub filters: Option<HashMap<String, serde_json::Value>>,
    /// The resource to export, such as `payouts`, `receipts`, or `members`.
    pub resource: CreateExportsRequestResource,
    /// Whether to send an email when the export is ready. Defaults to `true`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub send_email: Option<bool>,
    /// IANA timezone for date columns, such as `America/New_York`. Defaults to `UTC`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub timezone: Option<String>,
}

impl CreateExportsRequest {
    pub fn builder() -> CreateExportsRequestBuilder {
        <CreateExportsRequestBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct CreateExportsRequestBuilder {
    account_id: Option<String>,
    columns: Option<Vec<String>>,
    filters: Option<HashMap<String, serde_json::Value>>,
    resource: Option<CreateExportsRequestResource>,
    send_email: Option<bool>,
    timezone: Option<String>,
}

impl CreateExportsRequestBuilder {
    pub fn account_id(mut self, value: impl Into<String>) -> Self {
        self.account_id = Some(value.into());
        self
    }

    pub fn columns(mut self, value: Vec<String>) -> Self {
        self.columns = Some(value);
        self
    }

    pub fn filters(mut self, value: HashMap<String, serde_json::Value>) -> Self {
        self.filters = Some(value);
        self
    }

    pub fn resource(mut self, value: CreateExportsRequestResource) -> Self {
        self.resource = Some(value);
        self
    }

    pub fn send_email(mut self, value: bool) -> Self {
        self.send_email = Some(value);
        self
    }

    pub fn timezone(mut self, value: impl Into<String>) -> Self {
        self.timezone = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`CreateExportsRequest`].
    /// This method will fail if any of the following fields are not set:
    /// - [`resource`](CreateExportsRequestBuilder::resource)
    pub fn build(self) -> Result<CreateExportsRequest, BuildError> {
        Ok(CreateExportsRequest {
            account_id: self.account_id,
            columns: self.columns,
            filters: self.filters,
            resource: self
                .resource
                .ok_or_else(|| BuildError::missing_field("resource"))?,
            send_email: self.send_email,
            timezone: self.timezone,
        })
    }
}
