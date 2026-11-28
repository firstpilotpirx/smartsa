/// How a file stands in a diff.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FileStatus {
    /// Added or changed: its new side has text.
    Changed,
    /// Removed: no new side.
    Deleted,
    /// Git shows no text diff for it.
    Binary,
}

/// One file of a unified diff: its path on the new side (the old path when
/// deleted), its status and the changed lines of its new side, sorted.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FileDiff {
    pub path: String,
    pub status: FileStatus,
    pub lines: Vec<u32>,
}
