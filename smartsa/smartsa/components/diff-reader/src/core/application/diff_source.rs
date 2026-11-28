use std::path::Path;

use crate::core::domain::diff_failure::DiffFailure;
use crate::core::domain::diff_mode::DiffMode;
use crate::core::domain::source_diff::SourceDiff;

/// Port: the changes of a mode, read from the folder `cwd`.
#[cfg_attr(test, mockall::automock)]
pub trait DiffSource: Send + Sync {
    /// # Errors
    ///
    /// The changes cannot be read: no repository, an unknown ref, a failed
    /// command or an unreadable diff.
    fn diff(&self, cwd: &Path, mode: &DiffMode) -> Result<SourceDiff, DiffFailure>;
}
