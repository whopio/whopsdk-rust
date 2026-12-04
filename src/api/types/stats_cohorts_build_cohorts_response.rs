pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct BuildCohortsResponse {
    #[serde(default)]
    pub data: StatsCohorts,
}

impl BuildCohortsResponse {
    pub fn builder() -> BuildCohortsResponseBuilder {
        <BuildCohortsResponseBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct BuildCohortsResponseBuilder {
    data: Option<StatsCohorts>,
}

impl BuildCohortsResponseBuilder {
    pub fn data(mut self, value: StatsCohorts) -> Self {
        self.data = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`BuildCohortsResponse`].
    /// This method will fail if any of the following fields are not set:
    /// - [`data`](BuildCohortsResponseBuilder::data)
    pub fn build(self) -> Result<BuildCohortsResponse, BuildError> {
        Ok(BuildCohortsResponse {
            data: self.data.ok_or_else(|| BuildError::missing_field("data"))?,
        })
    }
}
