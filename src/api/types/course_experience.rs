pub use crate::prelude::*;

/// The parent experience that this course belongs to.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct CourseExperience {
    /// The unique identifier for the experience.
    #[serde(default)]
    pub id: String,
}

impl CourseExperience {
    pub fn builder() -> CourseExperienceBuilder {
        <CourseExperienceBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct CourseExperienceBuilder {
    id: Option<String>,
}

impl CourseExperienceBuilder {
    pub fn id(mut self, value: impl Into<String>) -> Self {
        self.id = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`CourseExperience`].
    /// This method will fail if any of the following fields are not set:
    /// - [`id`](CourseExperienceBuilder::id)
    pub fn build(self) -> Result<CourseExperience, BuildError> {
        Ok(CourseExperience {
            id: self.id.ok_or_else(|| BuildError::missing_field("id"))?,
        })
    }
}
