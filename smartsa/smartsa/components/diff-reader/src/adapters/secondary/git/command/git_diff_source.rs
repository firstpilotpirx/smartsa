use std::path::Path;

use super::git_command::{self, DIFF_FLAGS};
use crate::core::application::diff_source::DiffSource;
use crate::core::domain::commit_range::CommitRange;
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

/// The commit id `name` points to; `None` when it names no commit, as the
/// parent of a root commit or the head of a repository with no commit.
fn commit_if_any(root: &Path, name: &str) -> Result<Option<String>, DiffFailure> {
    let spec = format!("{name}^{{commit}}");
    let output = git_command::run(root, &["rev-parse", "--verify", "--quiet", &spec])?;
    Ok(output
        .success
        .then(|| String::from_utf8_lossy(&output.stdout).trim().to_owned()))
}

fn commits(root: &Path, from: Option<String>, to: String) -> CommitRange {
    CommitRange {
        root: root.to_path_buf(),
        from,
        to,
    }
}

fn read(root: &Path, mode: &DiffMode) -> Result<SourceDiff, DiffFailure> {
    let working_tree = || Revision::WorkingTree {
        root: root.to_path_buf(),
    };
    let index = || Revision::Index {
        root: root.to_path_buf(),
    };
    let head_if_any = || -> Result<Option<Revision>, DiffFailure> {
        Ok(commit_if_any(root, "HEAD")?.map(|head| at_commit(root, head)))
    };
    let diff = match mode {
        DiffMode::Branch { base } => {
            let base_commit = git_command::commit_of(root, base)?;
            let head = git_command::commit_of(root, "HEAD")?;
            let merge_base = git_command::text(root, &["merge-base", &base_commit, &head])?;
            let merge_base = merge_base.trim().to_owned();
            SourceDiff {
                content: patch(root, &["diff", &merge_base, &head])?,
                revision: at_commit(root, head.clone()),
                before: Some(at_commit(root, merge_base.clone())),
                commits: Some(commits(root, Some(merge_base), head)),
            }
        }
        DiffMode::Range { from, to } => {
            let from_commit = git_command::commit_of(root, from)?;
            let to_commit = git_command::commit_of(root, to)?;
            SourceDiff {
                content: patch(root, &["diff", &from_commit, &to_commit])?,
                revision: at_commit(root, to_commit.clone()),
                before: Some(at_commit(root, from_commit.clone())),
                commits: Some(commits(root, Some(from_commit), to_commit)),
            }
        }
        DiffMode::Uncommitted => {
            let head = git_command::commit_of(root, "HEAD")?;
            SourceDiff {
                content: uncommitted(root, &head)?,
                revision: working_tree(),
                before: Some(at_commit(root, head)),
                commits: None,
            }
        }
        DiffMode::Staged => SourceDiff {
            content: patch(root, &["diff", "--cached"])?,
            revision: index(),
            before: head_if_any()?,
            commits: None,
        },
        DiffMode::Unstaged => SourceDiff {
            content: patch(root, &["diff"])?,
            revision: working_tree(),
            before: Some(index()),
            commits: None,
        },
        DiffMode::LastCommit => {
            let head = git_command::commit_of(root, "HEAD")?;
            let parent = commit_if_any(root, &format!("{head}^"))?;
            SourceDiff {
                content: patch(root, &["show", "--format=", &head])?,
                revision: at_commit(root, head.clone()),
                before: parent.map(|parent| at_commit(root, parent)),
                commits: Some(commits(root, None, head)),
            }
        }
        DiffMode::AllFiles => SourceDiff {
            content: every_file(root)?,
            revision: working_tree(),
            before: None,
            commits: None,
        },
        DiffMode::DiffFile { .. } | DiffMode::Stdin { .. } => {
            return Err(DiffFailure::git_failed(
                "diff",
                "a ready diff is read without git",
            ));
        }
    };
    Ok(diff)
}

/// `git log` of the commits of `commits` that change `path`, oldest first,
/// each full message ended by a NUL.
fn log(commits: &CommitRange, path: &str) -> Result<String, DiffFailure> {
    let range = commits
        .from
        .as_ref()
        .map(|from| format!("{from}..{}", commits.to));
    let mut args = vec!["log", "--reverse", "--format=%B%x00"];
    match &range {
        Some(range) => args.push(range),
        None => args.extend(["-1", commits.to.as_str()]),
    }
    args.extend(["--", path]);
    git_command::text(&commits.root, &args)
}

impl DiffSource for GitDiffSource {
    fn diff(&self, cwd: &Path, mode: &DiffMode) -> Result<SourceDiff, DiffFailure> {
        let root = git_command::top_level(cwd)?;
        read(&root, mode)
    }

    fn messages(&self, commits: &CommitRange, path: &str) -> Result<Vec<String>, DiffFailure> {
        Ok(log(commits, path)?
            .split('\0')
            .map(|message| message.trim().to_owned())
            .filter(|message| !message.is_empty())
            .collect())
    }
}
