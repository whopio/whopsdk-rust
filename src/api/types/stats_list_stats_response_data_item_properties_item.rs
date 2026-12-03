pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct ListStatsResponseDataItemPropertiesItem {
    /// What the property is.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    /// Key of the property. Pass it as `breakdown_by`, or as a filter with a comma-separated list of values.
    #[serde(default)]
    pub key: String,
}

impl ListStatsResponseDataItemPropertiesItem {
    pub fn builder() -> ListStatsResponseDataItemPropertiesItemBuilder {
        <ListStatsResponseDataItemPropertiesItemBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct ListStatsResponseDataItemPropertiesItemBuilder {
    description: Option<String>,
    key: Option<String>,
}

impl ListStatsResponseDataItemPropertiesItemBuilder {
    pub fn description(mut self, value: impl Into<String>) -> Self {
        self.description = Some(value.into());
        self
    }

    pub fn key(mut self, value: impl Into<String>) -> Self {
        self.key = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`ListStatsResponseDataItemPropertiesItem`].
    /// This method will fail if any of the following fields are not set:
    /// - [`key`](ListStatsResponseDataItemPropertiesItemBuilder::key)
    pub fn build(self) -> Result<ListStatsResponseDataItemPropertiesItem, BuildError> {
        Ok(ListStatsResponseDataItemPropertiesItem {
            description: self.description,
            key: self.key.ok_or_else(|| BuildError::missing_field("key"))?,
        })
    }
}
