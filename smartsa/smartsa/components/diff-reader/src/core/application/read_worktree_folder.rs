use std::path::Path;

use super::folder_source::FolderSource;
use super::repository_root::RepositoryRoot;

/// Use case: the files of one working-tree folder, such as the other files
/// of a changed file's package; never the files of a subfolder.
pub struct ReadWorktreeFolder {
    root: Box<dyn RepositoryRoot>,
    git: Box<dyn FolderSource>,
    plain: Box<dyn FolderSource>,
}

impl ReadWorktreeFolder {
    /// `git` lists the files git does not ignore, `plain` every file on disk.
    #[must_use]
    pub fn new(
        root: Box<dyn RepositoryRoot>,
        git: Box<dyn FolderSource>,
        plain: Box<dyn FolderSource>,
    ) -> Self {
        Self { root, git, plain }
    }

    /// The files directly in `folder` (repository-relative, empty for the
    /// top folder), sorted: under the repository top level of `cwd` and
    /// only those git does not ignore when `git` is true, else under `cwd`
    /// itself with no git run; empty when the folder is missing or cannot
    /// be listed.
    #[must_use]
    pub fn read(&self, cwd: &Path, folder: &str, git: bool) -> Vec<String> {
        let folder = folder.trim_end_matches('/');
        let listed = if git {
            let Some(root) = self.root.top_level(cwd) else {
                return Vec::new();
            };
            self.git.files(&root, folder)
        } else {
            self.plain.files(cwd, folder)
        };
        let mut files: Vec<String> = listed
            .unwrap_or_default()
            .into_iter()
            .filter(|path| parent(path) == folder)
            .collect();
        files.sort();
        files.dedup();
        files
    }
}

/// The folder of a repository-relative path; empty for a top-level file.
fn parent(path: &str) -> &str {
    path.rsplit_once('/').map_or("", |(folder, _)| folder)
}

#[cfg(test)]
#[path = "read_worktree_folder_test.rs"]
mod read_worktree_folder_test;
