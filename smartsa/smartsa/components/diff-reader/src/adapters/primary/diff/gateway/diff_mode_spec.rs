use std::path::PathBuf;

/// The check mode, as other components name it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DiffModeSpec {
    /// The current branch against the point where it left `base`.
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
    /// A ready unified diff in a file; a relative path starts at `cwd`.
    DiffFile(PathBuf),
    /// A ready unified diff, the text read from the standard input.
    Stdin(String),
    /// Every tracked file with all its lines.
    AllFiles,
}
