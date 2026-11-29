use std::path::Path;

use super::repository_root::RepositoryRoot;
use super::text_source::TextSource;
use crate::core::domain::file_text;
use crate::core::domain::revision::Revision;

/// Use case: the working-tree text of one file that is not in the diff, such
/// as the pair file of a test.
pub struct ReadWorktreeFile {
    root: Box<dyn RepositoryRoot>,
    text: Box<dyn TextSource>,
}

impl ReadWorktreeFile {
    #[must_use]
    pub fn new(root: Box<dyn RepositoryRoot>, text: Box<dyn TextSource>) -> Self {
        Self { root, text }
    }

    /// The text of `path` under the repository top level of `cwd` when `git`
    /// is true, else under `cwd` itself with no git run; `None` when the
    /// file is missing, unreadable, binary or not UTF-8.
    #[must_use]
    pub fn read(&self, cwd: &Path, path: &str, git: bool) -> Option<String> {
        let root = if git {
            self.root.top_level(cwd)?
        } else {
            cwd.to_path_buf()
        };
        let bytes = self
            .text
            .text(&Revision::WorkingTree { root }, path)
            .ok()??;
        file_text::decode(bytes)
    }
}

#[cfg(test)]
#[path = "read_worktree_file_test.rs"]
mod read_worktree_file_test;
