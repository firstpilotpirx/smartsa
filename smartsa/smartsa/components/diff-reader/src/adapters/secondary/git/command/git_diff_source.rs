use std::path::Path;

use super::git_command::{self, DIFF_FLAGS};
use crate::core::application::diff_source::DiffSource;
use crate::core::domain::diff_failure::DiffFailure;
use crate::core::domain::diff_mode::DiffMode;
use crate::core::domain::revision::Revision;
use crate::core::domain::source_diff::{DiffContent, SourceDiff};

/// The changes of the git modes, read by running `git`.
#[derive(Debug, Default)]
pub struct GitDiffSource;

impl GitDiffSource {
    #[must_use]
    pub fn new() -> Self {
        Self
    }
}

/// The text of `git <args> <DIFF_FLAGS>`.
fn diff_text(root: &Path, args: &[&str]) -> Result<String, DiffFailure> {
    let mut all: Vec<&str> = args.to_vec();
    all.extend(DIFF_FLAGS);
    git_command::text(root, &all)
}

/// A unified diff from `git <args> <DIFF_FLAGS>`, with no untracked files.
fn patch(root: &Path, args: &[&str]) -> Result<DiffContent, DiffFailure> {
    diff_text(root, args).map(|text| DiffContent::Patch {
        text,
        untracked: Vec::new(),
    })
}

fn at_commit(root: &Path, commit: String) -> Revision {
    Revision::Commit {
        root: root.to_path_buf(),
        commit,
    }
}

/// The paths of `git ls-files -z <args>`, root-relative.
fn listed(root: &Path, args: &[&str]) -> Result<Vec<String>, DiffFailure> {
    let mut all = vec!["ls-files", "-z"];
    all.extend(args);
    let listing = git_command::text(root, &all)?;
    Ok(listing
        .split('\0')
        .filter(|path| !path.is_empty())
        .map(str::to_owned)
        .collect())
}

/// Every file git does not ignore, tracked or untracked.
fn every_file(root: &Path) -> Result<DiffContent, DiffFailure> {
    listed(root, &["--cached", "--others", "--exclude-standard"]).map(DiffContent::WholeFiles)
}

/// The uncommitted diff with the untracked files git does not ignore.
fn uncommitted(root: &Path, head: &str) -> Result<DiffContent, DiffFailure> {
    Ok(DiffContent::Patch {
        text: diff_text(root, &["diff", head])?,
        untracked: listed(root, &["--others", "--exclude-standard"])?,
    })
}

fn read(root: &Path, mode: &DiffMode) -> Result<SourceDiff, DiffFailure> {
    let working_tree = || Revision::WorkingTree {
        root: root.to_path_buf(),
    };
    let (content, revision) = match mode {
        DiffMode::Branch { base } => {
            let base_commit = git_command::commit_of(root, base)?;
            let head = git_command::commit_of(root, "HEAD")?;
            let merge_base = git_command::text(root, &["merge-base", &base_commit, &head])?;
            let content = patch(root, &["diff", merge_base.trim(), &head])?;
            (content, at_commit(root, head))
        }
        DiffMode::Range { from, to } => {
            let from_commit = git_command::commit_of(root, from)?;
            let to_commit = git_command::commit_of(root, to)?;
            let content = patch(root, &["diff", &from_commit, &to_commit])?;
            (content, at_commit(root, to_commit))
        }
        DiffMode::Uncommitted => {
            let head = git_command::commit_of(root, "HEAD")?;
            (uncommitted(root, &head)?, working_tree())
        }
        DiffMode::Staged => (
            patch(root, &["diff", "--cached"])?,
            Revision::Index {
                root: root.to_path_buf(),
            },
        ),
        DiffMode::Unstaged => (patch(root, &["diff"])?, working_tree()),
        DiffMode::LastCommit => {
            let head = git_command::commit_of(root, "HEAD")?;
            let content = patch(root, &["show", "--format=", &head])?;
            (content, at_commit(root, head))
        }
        DiffMode::AllFiles => (every_file(root)?, working_tree()),
        DiffMode::DiffFile { .. } | DiffMode::Stdin { .. } => {
            return Err(DiffFailure::git_failed(
                "diff",
                "a ready diff is read without git",
            ));
        }
    };
    Ok(SourceDiff { content, revision })
}

impl DiffSource for GitDiffSource {
    fn diff(&self, cwd: &Path, mode: &DiffMode) -> Result<SourceDiff, DiffFailure> {
        let root = git_command::top_level(cwd)?;
        read(&root, mode)
    }
}
