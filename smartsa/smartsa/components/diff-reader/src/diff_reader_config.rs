use crate::adapters::primary::diff::gateway::diff_gateway::DiffGateway;
use crate::adapters::secondary::disk::folder::disk_folder_source::DiskFolderSource;
use crate::adapters::secondary::git::command::git_diff_source::GitDiffSource;
use crate::adapters::secondary::git::command::git_folder_source::GitFolderSource;
use crate::adapters::secondary::git::command::git_repository_root::GitRepositoryRoot;
use crate::adapters::secondary::git::command::git_text_source::GitTextSource;
use crate::adapters::secondary::patch::file::patch_diff_source::PatchDiffSource;
use crate::core::application::read_changes::ReadChanges;
use crate::core::application::read_top_commit::ReadTopCommit;
use crate::core::application::read_worktree_file::ReadWorktreeFile;
use crate::core::application::read_worktree_folder::ReadWorktreeFolder;

/// Wires the git and patch sources into the use cases and their gateway.
pub struct DiffReaderConfig;

impl DiffReaderConfig {
    /// The gateway that reads git through the `git` command, a ready diff
    /// from a file or the standard input text, and working-tree files from
    /// the disk.
    #[must_use]
    pub fn gateway() -> DiffGateway {
        DiffGateway::new(
            ReadChanges::new(
                Box::new(GitDiffSource::new()),
                Box::new(PatchDiffSource::new()),
                Box::new(GitTextSource::new()),
            ),
            ReadWorktreeFile::new(
                Box::new(GitRepositoryRoot::new()),
                Box::new(GitTextSource::new()),
            ),
            ReadWorktreeFolder::new(
                Box::new(GitRepositoryRoot::new()),
                Box::new(GitFolderSource::new()),
                Box::new(DiskFolderSource::new()),
            ),
            ReadTopCommit::new(Box::new(GitRepositoryRoot::new())),
        )
    }
}
