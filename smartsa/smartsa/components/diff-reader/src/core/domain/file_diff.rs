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

/// One hunk of a file: its new side `+new_start,new_count` and the lines of
/// its old side (context and removed lines), in order, without their mark.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Hunk {
    pub new_start: u32,
    pub new_count: u32,
    pub old_lines: Vec<String>,
}

/// One file of a unified diff: its path on the new side (the old path when
/// deleted), its path on the old side (`None` for a new file), its status,
/// the changed lines of its new side, sorted, and its hunks in diff order.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FileDiff {
    pub path: String,
    pub old_path: Option<String>,
    pub status: FileStatus,
    pub lines: Vec<u32>,
    pub hunks: Vec<Hunk>,
}
