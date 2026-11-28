/// What a run checks: one check mode.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Mode {
    /// The current branch against the point where it left `base`.
    Base { base: String },
    /// The diff between two refs.
    Range { from: String, to: String },
    /// Staged and unstaged changes against HEAD.
    Uncommitted,
    /// Only staged changes.
    Staged,
    /// Only unstaged changes.
    Unstaged,
    /// HEAD against its parent.
    LastCommit,
    /// A ready unified diff from a file.
    DiffFile { path: String },
    /// A ready unified diff from standard input.
    Stdin,
    /// Every file of the repository.
    All,
}

impl Mode {
    /// The mode as the merged-settings view shows it.
    #[must_use]
    pub fn text(&self) -> String {
        match self {
            Self::Base { base } => format!("branch against {base}"),
            Self::Range { from, to } => format!("range {from}..{to}"),
            Self::Uncommitted => "uncommitted changes".to_owned(),
            Self::Staged => "staged changes".to_owned(),
            Self::Unstaged => "unstaged changes".to_owned(),
            Self::LastCommit => "the last commit".to_owned(),
            Self::DiffFile { path } => format!("diff file {path}"),
            Self::Stdin => "diff from standard input".to_owned(),
            Self::All => "every file".to_owned(),
        }
    }
}

#[cfg(test)]
#[path = "mode_test.rs"]
mod mode_test;
