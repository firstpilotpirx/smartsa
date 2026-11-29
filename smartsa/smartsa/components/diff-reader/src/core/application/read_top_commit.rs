use std::path::Path;

use super::repository_root::RepositoryRoot;
use crate::core::domain::diff_mode::DiffMode;

/// Use case: the commit at the top of a mode's checked change: the `to` ref
/// of a range, HEAD for the other git modes, none for a ready diff.
pub struct ReadTopCommit {
    root: Box<dyn RepositoryRoot>,
}

impl ReadTopCommit {
    #[must_use]
    pub fn new(root: Box<dyn RepositoryRoot>) -> Self {
        Self { root }
    }

    /// The commit id; `None` for a ready diff, or when the ref names no
    /// commit or `cwd` is in no repository.
    #[must_use]
    pub fn read(&self, cwd: &Path, mode: &DiffMode) -> Option<String> {
        let name = match mode {
            DiffMode::DiffFile { .. } | DiffMode::Stdin { .. } => return None,
            DiffMode::Range { to, .. } => to.as_str(),
            _ => "HEAD",
        };
        self.root.commit(cwd, name)
    }
}

#[cfg(test)]
#[path = "read_top_commit_test.rs"]
mod read_top_commit_test;
