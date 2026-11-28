use std::path::PathBuf;

/// What a run checks: which files and lines count as changed.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DiffMode {
    /// The commits of the branch since it left `base`.
    Branch { base: String },
    /// The diff between two refs.
    Range { from: String, to: String },
    /// Staged and unstaged changes against HEAD.
    Uncommitted,
    /// Only staged changes.
    Staged,
    /// Only unstaged changes.
    Unstaged,
    /// The last commit.
    LastCommit,
    /// A ready unified diff in a file.
    DiffFile { path: PathBuf },
    /// A ready unified diff read from the standard input.
    Stdin { text: String },
    /// Every tracked file with all its lines.
    AllFiles,
}

impl DiffMode {
    /// Whether the mode reads a git repository; a ready diff needs no git.
    #[must_use]
    pub fn needs_git(&self) -> bool {
        !matches!(self, Self::DiffFile { .. } | Self::Stdin { .. })
    }
}

#[cfg(test)]
#[path = "diff_mode_test.rs"]
mod diff_mode_test;
