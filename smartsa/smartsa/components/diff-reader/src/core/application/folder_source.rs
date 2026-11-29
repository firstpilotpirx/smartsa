use std::path::Path;

use crate::core::domain::diff_failure::DiffFailure;

/// Port: the files under one folder of a working tree, as paths relative to
/// `root` with `/`, in any order; files of subfolders may be among them.
#[cfg_attr(test, mockall::automock)]
pub trait FolderSource: Send + Sync {
    /// The files under `folder` (relative to `root`; empty is `root` itself).
    ///
    /// # Errors
    ///
    /// The folder cannot be listed for another reason than being missing.
    fn files(&self, root: &Path, folder: &str) -> Result<Vec<String>, DiffFailure>;
}
