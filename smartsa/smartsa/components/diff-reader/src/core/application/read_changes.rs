use std::path::Path;

use super::diff_source::DiffSource;
use super::text_source::TextSource;
use crate::core::domain::changed_file::ChangedFile;
use crate::core::domain::diff_failure::DiffFailure;
use crate::core::domain::diff_mode::DiffMode;
use crate::core::domain::exclude_paths::ExcludePaths;
use crate::core::domain::file_diff::FileStatus;
use crate::core::domain::file_text;
use crate::core::domain::source_diff::DiffContent;
use crate::core::domain::unified_diff::UnifiedDiff;

/// Use case: the changed files of a mode, excluded, deleted and binary files
/// dropped, each with the text of the checked version.
pub struct ReadChanges {
    git: Box<dyn DiffSource>,
    patch: Box<dyn DiffSource>,
    text: Box<dyn TextSource>,
}

impl ReadChanges {
    /// `git` serves the modes that read a repository, `patch` a ready diff.
    #[must_use]
    pub fn new(
        git: Box<dyn DiffSource>,
        patch: Box<dyn DiffSource>,
        text: Box<dyn TextSource>,
    ) -> Self {
        Self { git, patch, text }
    }

    /// The changed files by path.
    ///
    /// # Errors
    ///
    /// A bad exclude glob, a failed source or a file missing from the
    /// checked version.
    pub fn read(
        &self,
        cwd: &Path,
        mode: &DiffMode,
        exclude_paths: &[String],
    ) -> Result<Vec<ChangedFile>, DiffFailure> {
        let exclude = ExcludePaths::compile(exclude_paths)?;
        let source = if mode.needs_git() {
            &self.git
        } else {
            &self.patch
        };
        let diff = source.diff(cwd, mode)?;
        let mut files = Vec::new();
        for candidate in candidates(diff.content) {
            if exclude.matches(&candidate.path) {
                continue;
            }
            let bytes = self
                .text
                .text(&diff.revision, &candidate.path)?
                .ok_or_else(|| DiffFailure::missing_file(&candidate.path))?;
            let Some(text) = file_text::decode(bytes) else {
                continue;
            };
            files.push(candidate.into_file(text));
        }
        files.sort_by(|a, b| a.path.cmp(&b.path));
        Ok(files)
    }
}

/// A file the diff names, before its text is read.
struct Candidate {
    path: String,
    /// The changed lines; `None` when every line counts.
    lines: Option<Vec<u32>>,
}

impl Candidate {
    fn into_file(self, text: String) -> ChangedFile {
        let whole_file = self.lines.is_none();
        let changed_lines = self.lines.unwrap_or_else(|| {
            let count = u32::try_from(text.lines().count()).unwrap_or(u32::MAX);
            (1..=count).collect()
        });
        ChangedFile {
            path: self.path,
            text,
            changed_lines,
            whole_file,
        }
    }
}

/// The files of a source's answer that may hold text: deleted and binary
/// files of a diff are dropped.
fn candidates(content: DiffContent) -> Vec<Candidate> {
    match content {
        DiffContent::Patch(text) => UnifiedDiff::parse(&text)
            .files
            .into_iter()
            .filter(|file| file.status == FileStatus::Changed)
            .map(|file| Candidate {
                path: file.path,
                lines: Some(file.lines),
            })
            .collect(),
        DiffContent::Tracked(paths) => paths
            .into_iter()
            .map(|path| Candidate { path, lines: None })
            .collect(),
    }
}

#[cfg(test)]
#[path = "read_changes_test.rs"]
mod read_changes_test;
