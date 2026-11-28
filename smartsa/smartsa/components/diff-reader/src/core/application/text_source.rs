use crate::core::domain::diff_failure::DiffFailure;
use crate::core::domain::revision::Revision;

/// Port: the bytes of a file at a revision; `None` when the file is missing.
#[cfg_attr(test, mockall::automock)]
pub trait TextSource: Send + Sync {
    /// # Errors
    ///
    /// The file cannot be read for another reason than being missing.
    fn text(&self, revision: &Revision, path: &str) -> Result<Option<Vec<u8>>, DiffFailure>;
}
