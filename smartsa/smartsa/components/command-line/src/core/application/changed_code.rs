use std::path::Path;

use super::run_failure::RunFailure;
use crate::core::domain::changed_file::ChangedFiles;
use crate::core::domain::mode::Mode;

/// Port: the changed files of a check mode, with the text that is cut.
#[cfg_attr(test, mockall::automock)]
pub trait ChangedCode {
    /// The changed files of `mode` in `cwd` and the deleted paths, files
    /// matching `exclude_paths` dropped; `stdin` is the diff text of the
    /// stdin mode.
    ///
    /// # Errors
    ///
    /// Why the changes cannot be read (no repository, an unknown ref, a
    /// missing file).
    fn read(
        &self,
        cwd: &Path,
        mode: &Mode,
        stdin: &str,
        exclude_paths: &[String],
    ) -> Result<ChangedFiles, RunFailure>;

    /// The commit at the top of `mode`'s checked change in `cwd`; `None`
    /// for a diff file or standard input, or with no such commit.
    fn top_commit(&self, cwd: &Path, mode: &Mode) -> Option<String>;
}
