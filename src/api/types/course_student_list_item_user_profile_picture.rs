pub use crate::prelude::*;

/// The user's profile picture attachment with URL, content type, and file metadata. Null if using a legacy profile picture.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct CourseStudentListItemUserProfilePicture {
    /// A pre-optimized URL for rendering this attachment on the client. This should be used for displaying attachments in apps.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub url: Option<String>,
}

impl CourseStudentListItemUserProfilePicture {
    pub fn builder() -> CourseStudentListItemUserProfilePictureBuilder {
        <CourseStudentListItemUserProfilePictureBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct CourseStudentListItemUserProfilePictureBuilder {
    url: Option<String>,
}

impl CourseStudentListItemUserProfilePictureBuilder {
    pub fn url(mut self, value: impl Into<String>) -> Self {
        self.url = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`CourseStudentListItemUserProfilePicture`].
    pub fn build(self) -> Result<CourseStudentListItemUserProfilePicture, BuildError> {
        Ok(CourseStudentListItemUserProfilePicture { url: self.url })
    }
}
