pub use crate::prelude::*;

/// Query parameters for exposures
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct ExposuresQueryRequest {
    /// Bucketing subject: the user, member, account, or anonymous ID the experiment's `bucket_by` assigns on. Only the identity matching `bucket_by` is used. When it is missing, evaluating a single flag fails and a `flag_keys` batch moves that experiment to `errors`. Subjects outside every treatment range receive `control`. `subject[account_id]` also enables account-level targeting rules. Experiment ownership comes from the top-level `account_id`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub subject: Option<ExposuresExperimentsRequestSubject>,
    /// Restricts batch evaluation to this related resource; omitted batches contain only unbound experiments.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub related_resource: Option<ExperimentResourceReference>,
    /// Flag or experiment to evaluate — the flag_key handle or the `expt_` id. Omit to return all flags the caller qualifies for.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub flag_key: Option<String>,
    /// Flags or experiments to evaluate in one request, as flag_key handles or `expt_` IDs. Each key gets the same evaluation and exposure as `flag_key`. The response leaves out of `exposures` a key it cannot assign to the subject and says why in `errors`. Do not send it with `flag_key`.
    #[serde(default)]
    pub flag_keys: Vec<Option<String>>,
    /// Owning account ID. Required when evaluating by flag_key or in a batch; optional for an expt_ ID.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub account_id: Option<String>,
    /// JSON-encoded scalar values that property targeting conditions match against. Numeric and boolean strings are coerced. Nested query keys such as properties[variant]=pro remain accepted for existing callers.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub properties: Option<String>,
    /// Set `false` to read an assignment without recording an exposure, such as when a client caches assignments up front and records the exposure when the arm is rendered. Omitted records the exposure.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub log_exposure: Option<bool>,
}

impl ExposuresQueryRequest {
    pub fn builder() -> ExposuresQueryRequestBuilder {
        <ExposuresQueryRequestBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct ExposuresQueryRequestBuilder {
    subject: Option<ExposuresExperimentsRequestSubject>,
    related_resource: Option<ExperimentResourceReference>,
    flag_key: Option<String>,
    flag_keys: Option<Vec<Option<String>>>,
    account_id: Option<String>,
    properties: Option<String>,
    log_exposure: Option<bool>,
}

impl ExposuresQueryRequestBuilder {
    pub fn subject(mut self, value: ExposuresExperimentsRequestSubject) -> Self {
        self.subject = Some(value);
        self
    }

    pub fn related_resource(mut self, value: ExperimentResourceReference) -> Self {
        self.related_resource = Some(value);
        self
    }

    pub fn flag_key(mut self, value: impl Into<String>) -> Self {
        self.flag_key = Some(value.into());
        self
    }

    pub fn flag_keys(mut self, value: Vec<Option<String>>) -> Self {
        self.flag_keys = Some(value);
        self
    }

    pub fn account_id(mut self, value: impl Into<String>) -> Self {
        self.account_id = Some(value.into());
        self
    }

    pub fn properties(mut self, value: impl Into<String>) -> Self {
        self.properties = Some(value.into());
        self
    }

    pub fn log_exposure(mut self, value: bool) -> Self {
        self.log_exposure = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`ExposuresQueryRequest`].
    /// This method will fail if any of the following fields are not set:
    /// - [`flag_keys`](ExposuresQueryRequestBuilder::flag_keys)
    pub fn build(self) -> Result<ExposuresQueryRequest, BuildError> {
        Ok(ExposuresQueryRequest {
            subject: self.subject,
            related_resource: self.related_resource,
            flag_key: self.flag_key,
            flag_keys: self
                .flag_keys
                .ok_or_else(|| BuildError::missing_field("flag_keys"))?,
            account_id: self.account_id,
            properties: self.properties,
            log_exposure: self.log_exposure,
        })
    }
}
