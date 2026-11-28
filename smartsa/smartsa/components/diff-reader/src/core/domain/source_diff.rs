use super::revision::Revision;

/// What a diff source gives for a mode.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DiffContent {
    /// A unified diff to parse.
    Patch(String),
    /// Paths whose every line counts as changed.
    Tracked(Vec<String>),
}

/// A source's answer: the changes and the version whose text is cut.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SourceDiff {
    pub content: DiffContent,
    pub revision: Revision,
}
