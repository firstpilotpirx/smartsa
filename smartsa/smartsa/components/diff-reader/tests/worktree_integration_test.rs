//! The working tree through the real gateway: a pair's file and a folder's
//! files, under the git top level in a git mode (files git does not ignore,
//! never those of a subfolder), under the run folder with a ready diff.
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

const SOURCE: &str = "package billing\n\nfunc Total() int {\n\treturn 1\n}\n";

fn write(root: &Path, path: &str, bytes: &[u8]) {
    let full = root.join(path);
    fs::create_dir_all(full.parent().unwrap()).unwrap();
    fs::write(full, bytes).unwrap();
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

/// A temp git repository holding `billing/invoice.go`, with a subfolder `tools`.
fn repo() -> TempDir {
    let dir = tempfile::tempdir().expect("temp folder");
    git(dir.path(), &["init", "-q", "-b", "main"]);
    write(dir.path(), "billing/invoice.go", SOURCE.as_bytes());
    fs::create_dir_all(dir.path().join("tools")).unwrap();
    dir
}

#[test]
fn a_git_mode_reads_the_file_under_the_git_top_level() {
    let dir = repo();
    let text = DiffReaderConfig::gateway().worktree_file(
        &dir.path().join("tools"),
        "billing/invoice.go",
        true,
    );
    assert_eq!(text.as_deref(), Some(SOURCE));
}

#[test]
fn a_ready_diff_reads_the_file_under_the_run_folder_with_no_git() {
    let dir = tempfile::tempdir().expect("temp folder");
    write(dir.path(), "billing/invoice.go", SOURCE.as_bytes());
    let text = DiffReaderConfig::gateway().worktree_file(dir.path(), "billing/invoice.go", false);
    assert_eq!(text.as_deref(), Some(SOURCE));
}

#[test]
fn a_ready_diff_reads_under_the_run_folder_not_the_git_top_level() {
    let dir = repo();
    write(dir.path(), "tools/billing/invoice.go", b"package tools\n");
    let text = DiffReaderConfig::gateway().worktree_file(
        &dir.path().join("tools"),
        "billing/invoice.go",
        false,
    );
    assert_eq!(text.as_deref(), Some("package tools\n"));
}

#[test]
fn a_missing_file_gives_none() {
    let dir = repo();
    let gateway = DiffReaderConfig::gateway();
    assert_eq!(
        gateway.worktree_file(dir.path(), "billing/missing.go", true),
        None
    );
    assert_eq!(
        gateway.worktree_file(dir.path(), "billing/missing.go", false),
        None
    );
}

#[test]
fn a_non_utf8_file_gives_none() {
    let dir = repo();
    write(dir.path(), "billing/blob.go", &[0xff, 0xfe, 0x00, 0x80]);
    assert_eq!(
        DiffReaderConfig::gateway().worktree_file(dir.path(), "billing/blob.go", true),
        None
    );
}

/// A temp git repository whose folder `billing` holds a committed, an
/// untracked and an ignored file and a subfolder `sub` with a file; the
/// folder `tools` is empty of code.
fn folder_repo() -> TempDir {
    let dir = tempfile::tempdir().expect("temp folder");
    git(dir.path(), &["init", "-q", "-b", "main"]);
    git(dir.path(), &["config", "user.email", "test@example.com"]);
    git(dir.path(), &["config", "user.name", "Test"]);
    write(dir.path(), ".gitignore", b"billing/Ignored.java\n");
    write(dir.path(), "billing/Invoice.java", b"package billing;\n");
    write(
        dir.path(),
        "billing/sub/Deep.java",
        b"package billing.sub;\n",
    );
    write(dir.path(), "tools/run.sh", b"echo\n");
    git(dir.path(), &["add", "."]);
    git(dir.path(), &["commit", "-q", "-m", "start"]);
    write(dir.path(), "billing/Order.java", b"package billing;\n");
    write(dir.path(), "billing/Ignored.java", b"package billing;\n");
    dir
}

#[test]
fn a_git_mode_lists_the_files_git_does_not_ignore_under_the_top_level() {
    let dir = folder_repo();
    let files =
        DiffReaderConfig::gateway().worktree_folder(&dir.path().join("tools"), "billing", true);
    assert_eq!(files, ["billing/Invoice.java", "billing/Order.java"]);
}

#[test]
fn a_ready_diff_lists_the_plain_folder_under_the_run_folder() {
    let dir = tempfile::tempdir().expect("temp folder");
    write(dir.path(), "billing/b.go", b"package billing\n");
    write(dir.path(), "billing/a.go", b"package billing\n");
    write(dir.path(), "billing/sub/c.go", b"package sub\n");
    let files = DiffReaderConfig::gateway().worktree_folder(dir.path(), "billing", false);
    assert_eq!(files, ["billing/a.go", "billing/b.go"]);
}

#[test]
fn the_root_folder_lists_its_files_with_no_prefix() {
    let dir = tempfile::tempdir().expect("temp folder");
    write(dir.path(), "main.go", b"package main\n");
    write(dir.path(), "billing/a.go", b"package billing\n");
    let files = DiffReaderConfig::gateway().worktree_folder(dir.path(), "", false);
    assert_eq!(files, ["main.go"]);
}

#[test]
fn a_missing_folder_lists_nothing() {
    let dir = folder_repo();
    let gateway = DiffReaderConfig::gateway();
    let none: Vec<String> = Vec::new();
    assert_eq!(gateway.worktree_folder(dir.path(), "gone", true), none);
    assert_eq!(gateway.worktree_folder(dir.path(), "gone", false), none);
}
