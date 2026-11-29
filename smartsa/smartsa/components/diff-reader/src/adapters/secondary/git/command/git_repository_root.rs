use std::path::{Path, PathBuf};

use super::git_command;
use crate::core::application::repository_root::RepositoryRoot;

/// The repository top level, read by running `git rev-parse --show-toplevel`.
#[derive(Debug, Default)]
pub struct GitRepositoryRoot;

impl GitRepositoryRoot {
    #[must_use]
    pub fn new() -> Self {
        Self
    }
}

impl RepositoryRoot for GitRepositoryRoot {
    fn top_level(&self, cwd: &Path) -> Option<PathBuf> {
        git_command::top_level(cwd).ok()
    }

    fn commit(&self, cwd: &Path, name: &str) -> Option<String> {
        git_command::commit_of(cwd, name).ok()
    }
}
