use std::path::Path;

use crate::core::domain::mode::Mode;

/// Port: a pair file that is not a changed file of the run, read from the
/// working tree.
#[cfg_attr(test, mockall::automock)]
pub trait PairFiles {
    /// The working-tree text of `path` for a run of `mode` in `cwd`; `None`
    /// for a missing or unreadable file.
    fn read(&self, cwd: &Path, mode: &Mode, path: &str) -> Option<String>;
}
