pub use crate::prelude::*;

/// The parent experience that this course belongs to.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct CourseListItemExperience {
    /// The unique identifier for the experience.
    #[serde(default)]
    pub id: String,
}

impl CourseListItemExperience {
    pub fn builder() -> CourseListItemExperienceBuilder {
        <CourseListItemExperienceBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct CourseListItemExperienceBuilder {
    id: Option<String>,
}

impl CourseListItemExperienceBuilder {
    pub fn id(mut self, value: impl Into<String>) -> Self {
        self.id = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`CourseListItemExperience`].
    /// This method will fail if any of the following fields are not set:
    /// - [`id`](CourseListItemExperienceBuilder::id)
    pub fn build(self) -> Result<CourseListItemExperience, BuildError> {
        Ok(CourseListItemExperience {
            id: self.id.ok_or_else(|| BuildError::missing_field("id"))?,
        })
    }
}
