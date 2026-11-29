//! The working-tree file of a pair: read under the git top level in a git
//! mode, under the run folder with a ready diff, through the real gateway.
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

/// A temp git repository holding `billing/invoice.go`, with a subfolder `tools`.
fn repo() -> TempDir {
    let dir = tempfile::tempdir().expect("temp folder");
    let status = Command::new("git")
        .arg("-C")
        .arg(dir.path())
        .args(["init", "-q", "-b", "main"])
        .status()
        .expect("git runs");
    assert!(status.success());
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
