pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct StatsPropertyValue {
    /// Value of the property, such as `payments` for `source`. `null` for the row that `breakdown_limit` sums the rest into.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<String>,
    /// Name of the value.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
}

impl StatsPropertyValue {
    pub fn builder() -> StatsPropertyValueBuilder {
        <StatsPropertyValueBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct StatsPropertyValueBuilder {
    id: Option<String>,
    name: Option<String>,
}

impl StatsPropertyValueBuilder {
    pub fn id(mut self, value: impl Into<String>) -> Self {
        self.id = Some(value.into());
        self
    }

    pub fn name(mut self, value: impl Into<String>) -> Self {
        self.name = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`StatsPropertyValue`].
    pub fn build(self) -> Result<StatsPropertyValue, BuildError> {
        Ok(StatsPropertyValue {
            id: self.id,
            name: self.name,
        })
    }
}
