use std::path::Path;

use super::diff_source::DiffSource;
use super::text_source::TextSource;
use crate::core::domain::changed_file::{ChangedFile, ChangedFiles};
use crate::core::domain::diff_failure::DiffFailure;
use crate::core::domain::diff_mode::DiffMode;
use crate::core::domain::exclude_paths::ExcludePaths;
use crate::core::domain::file_diff::{FileStatus, Hunk};
use crate::core::domain::file_text;
use crate::core::domain::old_text;
use crate::core::domain::source_diff::{DiffContent, SourceDiff};
use crate::core::domain::unified_diff::UnifiedDiff;

/// Between two commit messages of a file.
const MESSAGE_GAP: &str = "\n\n";

/// Use case: the changed files of a mode, excluded, deleted and binary files
/// dropped, each with the text of the checked version, the text before the
/// change, the commit messages that change it and its path before a rename;
/// beside them the paths of the deleted files that are not excluded.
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

    /// The changed files by path and the deleted paths, sorted.
    ///
    /// # Errors
    ///
    /// A bad exclude glob, a failed source or a file a diff names that is
    /// missing from the checked version.
    pub fn read(
        &self,
        cwd: &Path,
        mode: &DiffMode,
        exclude_paths: &[String],
    ) -> Result<ChangedFiles, DiffFailure> {
        let exclude = ExcludePaths::compile(exclude_paths)?;
        let source = if mode.needs_git() {
            &self.git
        } else {
            &self.patch
        };
        let diff = source.diff(cwd, mode)?;
        let ready = !mode.needs_git();
        let (candidates, mut deleted) = candidates(diff.content.clone());
        deleted.retain(|path| !exclude.matches(path));
        deleted.sort();
        let mut files = Vec::new();
        for candidate in candidates {
            if exclude.matches(&candidate.path) {
                continue;
            }
            let Some(bytes) = self.text.text(&diff.revision, &candidate.path)? else {
                if candidate.must_exist() {
                    return Err(DiffFailure::missing_file(&candidate.path));
                }
                continue;
            };
            let Some(text) = file_text::decode(bytes) else {
                continue;
            };
            let before_text = if ready {
                candidate.rebuilt(&text)
            } else {
                self.before_text(&diff, &candidate)?
            };
            let message = message(source.as_ref(), &diff, &candidate)?;
            files.push(candidate.into_file(text, before_text, message));
        }
        files.sort_by(|a, b| a.path.cmp(&b.path));
        Ok(ChangedFiles { files, deleted })
    }

    /// The text of a diff's file at the version the mode compares against,
    /// read at its old path; `None` for a new or untracked file.
    fn before_text(
        &self,
        diff: &SourceDiff,
        candidate: &Candidate,
    ) -> Result<Option<String>, DiffFailure> {
        let (Some(revision), Some(old_path)) = (&diff.before, &candidate.old_path) else {
            return Ok(None);
        };
        Ok(self
            .text
            .text(revision, old_path)?
            .and_then(file_text::decode))
    }
}

/// The messages of the mode's commits that change a diff's file, oldest
/// first, with a blank line between them.
fn message(
    source: &dyn DiffSource,
    diff: &SourceDiff,
    candidate: &Candidate,
) -> Result<Option<String>, DiffFailure> {
    let Some(commits) = &diff.commits else {
        return Ok(None);
    };
    if !candidate.must_exist() {
        return Ok(None);
    }
    let messages: Vec<String> = source
        .messages(commits, &candidate.path)?
        .iter()
        .map(|message| message.trim().to_owned())
        .filter(|message| !message.is_empty())
        .collect();
    Ok((!messages.is_empty()).then(|| messages.join(MESSAGE_GAP)))
}

/// Which lines of a candidate count as changed.
enum Lines {
    /// The lines a diff names; the file must exist in the checked version.
    Diff(Vec<u32>),
    /// Every line of an untracked file, with diff pieces.
    Untracked,
    /// Every line of a file of the every-file mode, with no diff pieces.
    WholeFile,
}

/// A file the source names, before its text is read: for a diff's file,
/// also its old path and hunks.
struct Candidate {
    path: String,
    lines: Lines,
    old_path: Option<String>,
    hunks: Vec<Hunk>,
}

impl Candidate {
    /// A diff names its files as present; a listed path may be gone.
    fn must_exist(&self) -> bool {
        matches!(self.lines, Lines::Diff(_))
    }

    /// The text before a ready diff, rebuilt from the checked text; `None`
    /// for a new file or a file the diff does not name.
    fn rebuilt(&self, text: &str) -> Option<String> {
        self.old_path
            .as_ref()
            .filter(|_| self.must_exist())
            .map(|_| old_text::rebuild(text, &self.hunks))
    }

    fn into_file(
        self,
        text: String,
        before_text: Option<String>,
        message: Option<String>,
    ) -> ChangedFile {
        let every_line = || {
            let count = u32::try_from(text.lines().count()).unwrap_or(u32::MAX);
            (1..=count).collect()
        };
        let (changed_lines, whole_file) = match self.lines {
            Lines::Diff(lines) => (lines, false),
            Lines::Untracked => (every_line(), false),
            Lines::WholeFile => (every_line(), true),
        };
        let old_path = self.old_path.filter(|old| *old != self.path);
        ChangedFile {
            path: self.path,
            text,
            changed_lines,
            whole_file,
            before_text,
            message,
            old_path,
        }
    }
}

/// Listed paths that may be files: a path ending in `/` is a folder.
fn listed(paths: Vec<String>, lines: fn() -> Lines) -> impl Iterator<Item = Candidate> {
    paths
        .into_iter()
        .filter(|path| !path.ends_with('/'))
        .map(move |path| Candidate {
            path,
            lines: lines(),
            old_path: None,
            hunks: Vec::new(),
        })
}

/// The files of a source's answer that may hold text, and the paths of the
/// files a diff deletes; binary files of a diff are dropped.
fn candidates(content: DiffContent) -> (Vec<Candidate>, Vec<String>) {
    match content {
        DiffContent::Patch { text, untracked } => {
            let files = UnifiedDiff::parse(&text).files;
            let deleted = files
                .iter()
                .filter(|file| file.status == FileStatus::Deleted)
                .map(|file| file.path.clone())
                .collect();
            let candidates = files
                .into_iter()
                .filter(|file| file.status == FileStatus::Changed)
                .map(|file| Candidate {
                    path: file.path,
                    lines: Lines::Diff(file.lines),
                    old_path: file.old_path,
                    hunks: file.hunks,
                })
                .chain(listed(untracked, || Lines::Untracked))
                .collect();
            (candidates, deleted)
        }
        DiffContent::WholeFiles(paths) => {
            (listed(paths, || Lines::WholeFile).collect(), Vec::new())
        }
    }
}

#[cfg(test)]
#[path = "read_changes_test.rs"]
mod read_changes_test;
