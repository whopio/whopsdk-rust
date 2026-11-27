pub use crate::prelude::*;

/// The user's profile picture attachment with URL, content type, and file metadata. Null if using a legacy profile picture.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct CourseStudentUserProfilePicture {
    /// A pre-optimized URL for rendering this attachment on the client. This should be used for displaying attachments in apps.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub url: Option<String>,
}

impl CourseStudentUserProfilePicture {
    pub fn builder() -> CourseStudentUserProfilePictureBuilder {
        <CourseStudentUserProfilePictureBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct CourseStudentUserProfilePictureBuilder {
    url: Option<String>,
}

impl CourseStudentUserProfilePictureBuilder {
    pub fn url(mut self, value: impl Into<String>) -> Self {
        self.url = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`CourseStudentUserProfilePicture`].
    pub fn build(self) -> Result<CourseStudentUserProfilePicture, BuildError> {
        Ok(CourseStudentUserProfilePicture { url: self.url })
    }
}
