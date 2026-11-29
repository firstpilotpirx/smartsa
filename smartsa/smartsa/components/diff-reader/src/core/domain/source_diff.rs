use super::commit_range::CommitRange;
use super::revision::Revision;

/// What a diff source gives for a mode.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DiffContent {
    /// A unified diff to parse, and the untracked paths whose every line
    /// counts as changed.
    Patch {
        text: String,
        untracked: Vec<String>,
    },
    /// Paths whose every line counts as changed, with no diff pieces.
    WholeFiles(Vec<String>),
}

/// A source's answer: the changes, the version whose text is cut, the
/// version the mode compares against (`None` when it has none, as for a
/// root commit) and the mode's commits (`None` for the working-tree modes).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SourceDiff {
    pub content: DiffContent,
    pub revision: Revision,
    pub before: Option<Revision>,
    pub commits: Option<CommitRange>,
}
