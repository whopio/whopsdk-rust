pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct BuildTimeSeriesResponse {
    #[serde(default)]
    pub data: StatsTimeSeries,
}

impl BuildTimeSeriesResponse {
    pub fn builder() -> BuildTimeSeriesResponseBuilder {
        <BuildTimeSeriesResponseBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct BuildTimeSeriesResponseBuilder {
    data: Option<StatsTimeSeries>,
}

impl BuildTimeSeriesResponseBuilder {
    pub fn data(mut self, value: StatsTimeSeries) -> Self {
        self.data = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`BuildTimeSeriesResponse`].
    /// This method will fail if any of the following fields are not set:
    /// - [`data`](BuildTimeSeriesResponseBuilder::data)
    pub fn build(self) -> Result<BuildTimeSeriesResponse, BuildError> {
        Ok(BuildTimeSeriesResponse {
            data: self.data.ok_or_else(|| BuildError::missing_field("data"))?,
        })
    }
}
