use std::path::Path;

use super::changed_file_view::ChangedFileView;
use super::diff_error::DiffError;
use super::diff_mode_spec::DiffModeSpec;
use super::diff_request::DiffRequest;
use crate::core::application::read_changes::ReadChanges;
use crate::core::application::read_top_commit::ReadTopCommit;
use crate::core::application::read_worktree_file::ReadWorktreeFile;
use crate::core::domain::changed_file::ChangedFile;
use crate::core::domain::diff_mode::DiffMode;

/// The diff reader as other components call it.
pub struct DiffGateway {
    changes: ReadChanges,
    worktree: ReadWorktreeFile,
    top_commit: ReadTopCommit,
}

impl DiffGateway {
    #[must_use]
    pub fn new(
        changes: ReadChanges,
        worktree: ReadWorktreeFile,
        top_commit: ReadTopCommit,
    ) -> Self {
        Self {
            changes,
            worktree,
            top_commit,
        }
    }

    /// The commit at the top of the mode's checked change in `cwd`: the
    /// `to` ref of a range, else HEAD; `None` for a ready diff or with no
    /// such commit.
    #[must_use]
    pub fn top_commit(&self, cwd: &Path, spec: &DiffModeSpec) -> Option<String> {
        self.top_commit.read(cwd, &mode(spec))
    }

    /// The changed files of the request's mode, by path.
    ///
    /// # Errors
    ///
    /// No repository, an unknown ref, an unreadable diff, a file missing
    /// from the working tree or a bad exclude glob.
    pub fn read(&self, request: &DiffRequest) -> Result<Vec<ChangedFileView>, DiffError> {
        let files =
            self.changes
                .read(&request.cwd, &mode(&request.mode), &request.exclude_paths)?;
        Ok(files.into_iter().map(view).collect())
    }

    /// The working-tree text of `path`: under the git top level of `cwd` in
    /// a git mode, under `cwd` itself with a ready diff (`git` false, no git
    /// run); `None` for a missing or non-UTF-8 file.
    #[must_use]
    pub fn worktree_file(&self, cwd: &Path, path: &str, git: bool) -> Option<String> {
        self.worktree.read(cwd, path, git)
    }
}

fn mode(spec: &DiffModeSpec) -> DiffMode {
    match spec {
        DiffModeSpec::Branch { base } => DiffMode::Branch { base: base.clone() },
        DiffModeSpec::Range { from, to } => DiffMode::Range {
            from: from.clone(),
            to: to.clone(),
        },
        DiffModeSpec::Uncommitted => DiffMode::Uncommitted,
        DiffModeSpec::Staged => DiffMode::Staged,
        DiffModeSpec::Unstaged => DiffMode::Unstaged,
        DiffModeSpec::LastCommit => DiffMode::LastCommit,
        DiffModeSpec::DiffFile(path) => DiffMode::DiffFile { path: path.clone() },
        DiffModeSpec::Stdin(text) => DiffMode::Stdin { text: text.clone() },
        DiffModeSpec::AllFiles => DiffMode::AllFiles,
    }
}

fn view(file: ChangedFile) -> ChangedFileView {
    ChangedFileView {
        path: file.path,
        text: file.text,
        changed_lines: file.changed_lines,
        whole_file: file.whole_file,
        before_text: file.before_text,
        message: file.message,
    }
}
