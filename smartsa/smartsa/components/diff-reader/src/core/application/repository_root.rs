use std::path::{Path, PathBuf};

/// Port: the top folder of the repository that holds a folder.
#[cfg_attr(test, mockall::automock)]
pub trait RepositoryRoot: Send + Sync {
    /// The top folder of the repository that holds `cwd`; `None` when `cwd`
    /// is in no repository.
    fn top_level(&self, cwd: &Path) -> Option<PathBuf>;
}
