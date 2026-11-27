pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct ResultsExperimentsResponse {
    /// One sentence that states what the readings show. `null` until a reading exists.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub conclusion: Option<String>,
    /// When the experiment concluded, as an ISO 8601 timestamp. `null` while still active.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ended_at: Option<String>,
    /// The experiment's flag_key.
    #[serde(default)]
    pub flag_key: String,
    /// Start of the reporting window, as an ISO 8601 date.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub from: Option<String>,
    /// Display name.
    #[serde(default)]
    pub name: String,
    /// The metric of the reading the experiment is judged on, one of the `metric` values in `stats`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub primary_stat: Option<String>,
    /// When the experiment began, as an ISO 8601 timestamp.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub started_at: Option<String>,
    /// One reading per target stat, with the arms it was read on. `null` when there are none.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub stats: Option<Vec<ExperimentReading>>,
    /// Current lifecycle state.
    pub status: ResultsExperimentsResponseStatus,
    /// End of the reporting window, as an ISO 8601 date.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub to: Option<String>,
}

impl ResultsExperimentsResponse {
    pub fn builder() -> ResultsExperimentsResponseBuilder {
        <ResultsExperimentsResponseBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct ResultsExperimentsResponseBuilder {
    conclusion: Option<String>,
    ended_at: Option<String>,
    flag_key: Option<String>,
    from: Option<String>,
    name: Option<String>,
    primary_stat: Option<String>,
    started_at: Option<String>,
    stats: Option<Vec<ExperimentReading>>,
    status: Option<ResultsExperimentsResponseStatus>,
    to: Option<String>,
}

impl ResultsExperimentsResponseBuilder {
    pub fn conclusion(mut self, value: impl Into<String>) -> Self {
        self.conclusion = Some(value.into());
        self
    }

    pub fn ended_at(mut self, value: impl Into<String>) -> Self {
        self.ended_at = Some(value.into());
        self
    }

    pub fn flag_key(mut self, value: impl Into<String>) -> Self {
        self.flag_key = Some(value.into());
        self
    }

    pub fn from(mut self, value: impl Into<String>) -> Self {
        self.from = Some(value.into());
        self
    }

    pub fn name(mut self, value: impl Into<String>) -> Self {
        self.name = Some(value.into());
        self
    }

    pub fn primary_stat(mut self, value: impl Into<String>) -> Self {
        self.primary_stat = Some(value.into());
        self
    }

    pub fn started_at(mut self, value: impl Into<String>) -> Self {
        self.started_at = Some(value.into());
        self
    }

    pub fn stats(mut self, value: Vec<ExperimentReading>) -> Self {
        self.stats = Some(value);
        self
    }

    pub fn status(mut self, value: ResultsExperimentsResponseStatus) -> Self {
        self.status = Some(value);
        self
    }

    pub fn to(mut self, value: impl Into<String>) -> Self {
        self.to = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`ResultsExperimentsResponse`].
    /// This method will fail if any of the following fields are not set:
    /// - [`flag_key`](ResultsExperimentsResponseBuilder::flag_key)
    /// - [`name`](ResultsExperimentsResponseBuilder::name)
    /// - [`status`](ResultsExperimentsResponseBuilder::status)
    pub fn build(self) -> Result<ResultsExperimentsResponse, BuildError> {
        Ok(ResultsExperimentsResponse {
            conclusion: self.conclusion,
            ended_at: self.ended_at,
            flag_key: self
                .flag_key
                .ok_or_else(|| BuildError::missing_field("flag_key"))?,
            from: self.from,
            name: self.name.ok_or_else(|| BuildError::missing_field("name"))?,
            primary_stat: self.primary_stat,
            started_at: self.started_at,
            stats: self.stats,
            status: self
                .status
                .ok_or_else(|| BuildError::missing_field("status"))?,
            to: self.to,
        })
    }
}
