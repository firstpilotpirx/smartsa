use std::path::PathBuf;

/// The commits of a mode, in the repository `root`: those after `from` up to
/// `to`, or the one commit `to` when `from` is `None`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CommitRange {
    pub root: PathBuf,
    pub from: Option<String>,
    pub to: String,
}
