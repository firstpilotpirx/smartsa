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

/// A unified diff from `git <args> <DIFF_FLAGS>`.
fn patch(root: &Path, args: &[&str]) -> Result<DiffContent, DiffFailure> {
    let mut all: Vec<&str> = args.to_vec();
    all.extend(DIFF_FLAGS);
    git_command::text(root, &all).map(|text| DiffContent::Patch {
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

fn tracked(root: &Path) -> Result<DiffContent, DiffFailure> {
    let listing = git_command::text(root, &["ls-files", "-z"])?;
    Ok(DiffContent::WholeFiles(
        listing
            .split('\0')
            .filter(|path| !path.is_empty())
            .map(str::to_owned)
            .collect(),
    ))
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
            (patch(root, &["diff", &head])?, working_tree())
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
        DiffMode::AllFiles => (tracked(root)?, working_tree()),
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
