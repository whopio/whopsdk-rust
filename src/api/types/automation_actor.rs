pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct AutomationActor {
    /// ID of the user, account or app, prefixed `user_`, `biz_` or `app_`.
    #[serde(default)]
    pub id: String,
    /// What acted: a `user`, an `account` through one of its API keys, or an `app`.
    pub resource_type: AutomationActorResourceType,
}

impl AutomationActor {
    pub fn builder() -> AutomationActorBuilder {
        <AutomationActorBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct AutomationActorBuilder {
    id: Option<String>,
    resource_type: Option<AutomationActorResourceType>,
}

impl AutomationActorBuilder {
    pub fn id(mut self, value: impl Into<String>) -> Self {
        self.id = Some(value.into());
        self
    }

    pub fn resource_type(mut self, value: AutomationActorResourceType) -> Self {
        self.resource_type = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`AutomationActor`].
    /// This method will fail if any of the following fields are not set:
    /// - [`id`](AutomationActorBuilder::id)
    /// - [`resource_type`](AutomationActorBuilder::resource_type)
    pub fn build(self) -> Result<AutomationActor, BuildError> {
        Ok(AutomationActor {
            id: self.id.ok_or_else(|| BuildError::missing_field("id"))?,
            resource_type: self
                .resource_type
                .ok_or_else(|| BuildError::missing_field("resource_type"))?,
        })
    }
}
