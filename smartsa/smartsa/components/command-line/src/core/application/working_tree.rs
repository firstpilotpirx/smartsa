use std::path::Path;

use crate::core::domain::mode::Mode;

/// Port: files of the working tree that are not changed files of the run,
/// such as the pair file of a test or the other files of a package.
#[cfg_attr(test, mockall::automock)]
pub trait WorkingTree {
    /// The working-tree text of `path` for a run of `mode` in `cwd`; `None`
    /// for a missing or unreadable file.
    fn read(&self, cwd: &Path, mode: &Mode, path: &str) -> Option<String>;

    /// The files directly in the folder `folder` (repository-relative, empty
    /// for the top folder) for a run of `mode` in `cwd`, sorted: in a git
    /// mode only those git does not ignore; the files matching
    /// `exclude_paths` left out.
    fn list(&self, cwd: &Path, mode: &Mode, folder: &str, exclude_paths: &[String]) -> Vec<String>;
}
