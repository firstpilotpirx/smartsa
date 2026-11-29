use std::fs;
use std::path::Path;

use crate::core::application::diff_source::DiffSource;
use crate::core::domain::commit_range::CommitRange;
use crate::core::domain::diff_failure::DiffFailure;
use crate::core::domain::diff_mode::DiffMode;
use crate::core::domain::revision::Revision;
use crate::core::domain::source_diff::{DiffContent, SourceDiff};

/// A ready unified diff from a file or the standard input text; runs no git.
#[derive(Debug, Default)]
pub struct PatchDiffSource;

impl PatchDiffSource {
    #[must_use]
    pub fn new() -> Self {
        Self
    }
}

/// The diff file's text; a relative path starts at `cwd`.
fn read_file(cwd: &Path, path: &Path) -> Result<String, DiffFailure> {
    fs::read_to_string(cwd.join(path))
        .map_err(|error| DiffFailure::unreadable_diff(path, &error.to_string()))
}

impl DiffSource for PatchDiffSource {
    fn diff(&self, cwd: &Path, mode: &DiffMode) -> Result<SourceDiff, DiffFailure> {
        let text = match mode {
            DiffMode::DiffFile { path } => read_file(cwd, path)?,
            DiffMode::Stdin { text } => text.clone(),
            _ => {
                return Err(DiffFailure::unreadable_diff(
                    Path::new("-"),
                    "this mode reads git, not a ready diff",
                ));
            }
        };
        Ok(SourceDiff {
            content: DiffContent::Patch {
                text,
                untracked: Vec::new(),
            },
            revision: Revision::WorkingTree {
                root: cwd.to_path_buf(),
            },
            before: None,
            commits: None,
        })
    }

    /// A ready diff has no commits.
    fn messages(&self, _commits: &CommitRange, _path: &str) -> Result<Vec<String>, DiffFailure> {
        Ok(Vec::new())
    }
}
