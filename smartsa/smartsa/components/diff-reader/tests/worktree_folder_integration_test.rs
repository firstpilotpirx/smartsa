//! The files of one working-tree folder: in a git mode those git does not
//! ignore under the git top level, with a ready diff the plain folder under
//! the run folder; never the files of a subfolder.
#![allow(
    clippy::expect_used,
    clippy::panic,
    clippy::unwrap_used,
    reason = "test code: a failed check is a panic"
)]

use std::fs;
use std::path::Path;
use std::process::Command;

use diff_reader::DiffReaderConfig;
use tempfile::TempDir;

fn write(root: &Path, path: &str, text: &str) {
    let full = root.join(path);
    fs::create_dir_all(full.parent().unwrap()).unwrap();
    fs::write(full, text).unwrap();
}

fn git(dir: &Path, args: &[&str]) {
    let status = Command::new("git")
        .arg("-C")
        .arg(dir)
        .args(args)
        .status()
        .expect("git runs");
    assert!(status.success(), "git {args:?}");
}

/// A temp git repository whose folder `billing` holds a committed, an
/// untracked and an ignored file and a subfolder `sub` with a file; the
/// folder `tools` is empty of code.
fn repo() -> TempDir {
    let dir = tempfile::tempdir().expect("temp folder");
    git(dir.path(), &["init", "-q", "-b", "main"]);
    git(dir.path(), &["config", "user.email", "test@example.com"]);
    git(dir.path(), &["config", "user.name", "Test"]);
    write(dir.path(), ".gitignore", "billing/Ignored.java\n");
    write(dir.path(), "billing/Invoice.java", "package billing;\n");
    write(
        dir.path(),
        "billing/sub/Deep.java",
        "package billing.sub;\n",
    );
    write(dir.path(), "tools/run.sh", "echo\n");
    git(dir.path(), &["add", "."]);
    git(dir.path(), &["commit", "-q", "-m", "start"]);
    write(dir.path(), "billing/Order.java", "package billing;\n");
    write(dir.path(), "billing/Ignored.java", "package billing;\n");
    dir
}

#[test]
fn a_git_mode_lists_the_files_git_does_not_ignore_under_the_top_level() {
    let dir = repo();
    let files =
        DiffReaderConfig::gateway().worktree_folder(&dir.path().join("tools"), "billing", true);
    assert_eq!(files, ["billing/Invoice.java", "billing/Order.java"]);
}

#[test]
fn a_ready_diff_lists_the_plain_folder_under_the_run_folder() {
    let dir = tempfile::tempdir().expect("temp folder");
    write(dir.path(), "billing/b.go", "package billing\n");
    write(dir.path(), "billing/a.go", "package billing\n");
    write(dir.path(), "billing/sub/c.go", "package sub\n");
    let files = DiffReaderConfig::gateway().worktree_folder(dir.path(), "billing", false);
    assert_eq!(files, ["billing/a.go", "billing/b.go"]);
}

#[test]
fn the_root_folder_lists_its_files_with_no_prefix() {
    let dir = tempfile::tempdir().expect("temp folder");
    write(dir.path(), "main.go", "package main\n");
    write(dir.path(), "billing/a.go", "package billing\n");
    let files = DiffReaderConfig::gateway().worktree_folder(dir.path(), "", false);
    assert_eq!(files, ["main.go"]);
}

#[test]
fn a_missing_folder_lists_nothing() {
    let dir = repo();
    let gateway = DiffReaderConfig::gateway();
    let none: Vec<String> = Vec::new();
    assert_eq!(gateway.worktree_folder(dir.path(), "gone", true), none);
    assert_eq!(gateway.worktree_folder(dir.path(), "gone", false), none);
}
