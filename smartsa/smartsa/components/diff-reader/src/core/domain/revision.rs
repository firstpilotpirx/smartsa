use std::path::PathBuf;

/// The version of the files a mode checks, in the folder `root` their paths
/// start from.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Revision {
    /// The files of a commit.
    Commit { root: PathBuf, commit: String },
    /// The staged files.
    Index { root: PathBuf },
    /// The files on the disk.
    WorkingTree { root: PathBuf },
}
