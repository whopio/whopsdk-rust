pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct ListStatsResponseDataItemPropertiesItem {
    /// Values of `mode` in which `breakdown_by` takes the property. The property breaks the metric down only in these modes. Empty when the metric cannot be broken down.
    #[serde(default)]
    pub breakdown_modes: Vec<String>,
    /// What the property is.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    /// Key of the property. Pass it as `breakdown_by`, or as a filter with a comma-separated list of values.
    #[serde(default)]
    pub key: String,
    /// Values of `mode` in which the property filters the metric. A read in another mode that filters by it returns a 400 error.
    #[serde(default)]
    pub modes: Vec<String>,
}

impl ListStatsResponseDataItemPropertiesItem {
    pub fn builder() -> ListStatsResponseDataItemPropertiesItemBuilder {
        <ListStatsResponseDataItemPropertiesItemBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct ListStatsResponseDataItemPropertiesItemBuilder {
    breakdown_modes: Option<Vec<String>>,
    description: Option<String>,
    key: Option<String>,
    modes: Option<Vec<String>>,
}

impl ListStatsResponseDataItemPropertiesItemBuilder {
    pub fn breakdown_modes(mut self, value: Vec<String>) -> Self {
        self.breakdown_modes = Some(value);
        self
    }

    pub fn description(mut self, value: impl Into<String>) -> Self {
        self.description = Some(value.into());
        self
    }

    pub fn key(mut self, value: impl Into<String>) -> Self {
        self.key = Some(value.into());
        self
    }

    pub fn modes(mut self, value: Vec<String>) -> Self {
        self.modes = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`ListStatsResponseDataItemPropertiesItem`].
    /// This method will fail if any of the following fields are not set:
    /// - [`breakdown_modes`](ListStatsResponseDataItemPropertiesItemBuilder::breakdown_modes)
    /// - [`key`](ListStatsResponseDataItemPropertiesItemBuilder::key)
    /// - [`modes`](ListStatsResponseDataItemPropertiesItemBuilder::modes)
    pub fn build(self) -> Result<ListStatsResponseDataItemPropertiesItem, BuildError> {
        Ok(ListStatsResponseDataItemPropertiesItem {
            breakdown_modes: self
                .breakdown_modes
                .ok_or_else(|| BuildError::missing_field("breakdown_modes"))?,
            description: self.description,
            key: self.key.ok_or_else(|| BuildError::missing_field("key"))?,
            modes: self
                .modes
                .ok_or_else(|| BuildError::missing_field("modes"))?,
        })
    }
}
