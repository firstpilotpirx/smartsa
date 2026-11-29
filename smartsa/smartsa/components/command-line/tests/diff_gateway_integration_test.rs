//! The secondary diff gateway against the real Diff reader gateway, over a
//! temp git repository with invented code.

use std::io;
use std::path::Path;
use std::process::Command;

use command_line::GatewayChangedCode;
use command_line::core::application::changed_code::ChangedCode;
use command_line::core::domain::changed_file::ChangedFile;
use command_line::core::domain::mode::Mode;
use diff_reader::DiffReaderConfig;
use tempfile::TempDir;

const FIRST: &str = "package shop\n\nfunc Total(a int) int {\n\treturn a\n}\n";
const SECOND: &str = "package shop\n\nfunc Total(a int) int {\n\treturn a + 1\n}\n";

fn git(dir: &Path, args: &[&str]) -> io::Result<()> {
    let status = Command::new("git").arg("-C").arg(dir).args(args).status()?;
    if status.success() {
        Ok(())
    } else {
        Err(io::Error::other(format!("git {args:?} failed")))
    }
}

/// A repository whose last commit changes line 4 of `shop/total.go`.
fn repository() -> io::Result<TempDir> {
    let dir = tempfile::tempdir()?;
    let root = dir.path();
    git(root, &["init", "-q", "-b", "main"])?;
    git(root, &["config", "user.name", "Test User"])?;
    git(root, &["config", "user.email", "test@example.invalid"])?;
    git(root, &["config", "commit.gpgsign", "false"])?;
    std::fs::create_dir_all(root.join("shop"))?;
    std::fs::write(root.join("shop/total.go"), FIRST)?;
    git(root, &["add", "."])?;
    git(root, &["commit", "-q", "-m", "first"])?;
    std::fs::write(root.join("shop/total.go"), SECOND)?;
    git(root, &["commit", "-q", "-am", "second"])?;
    Ok(dir)
}

fn changed_code() -> GatewayChangedCode {
    GatewayChangedCode::new(DiffReaderConfig::gateway())
}

#[test]
fn the_last_commit_gives_its_file_its_changed_lines_its_text_its_old_text_and_its_message() {
    let dir = repository().unwrap();
    let files = changed_code()
        .read(dir.path(), &Mode::LastCommit, "", &[])
        .unwrap()
        .files;
    assert_eq!(
        files,
        [ChangedFile {
            path: "shop/total.go".into(),
            text: SECOND.into(),
            changed_lines: vec![4],
            whole_file: false,
            before_text: Some(FIRST.into()),
            message: Some("second".into()),
            old_path: None,
        }]
    );
}

#[test]
fn every_file_marks_the_whole_file() {
    let dir = repository().unwrap();
    let files = changed_code()
        .read(dir.path(), &Mode::All, "", &[])
        .unwrap()
        .files;
    assert_eq!(files.len(), 1);
    assert!(files[0].whole_file);
}

fn base_mode(base: &str) -> Mode {
    Mode::Base { base: base.into() }
}

#[test]
fn the_base_mode_reads_the_branch_against_its_base() {
    let dir = repository().unwrap();
    git(dir.path(), &["branch", "old", "HEAD~1"]).unwrap();
    let since_old = changed_code()
        .read(dir.path(), &base_mode("old"), "", &[])
        .unwrap()
        .files;
    let since_main = changed_code()
        .read(dir.path(), &base_mode("main"), "", &[])
        .unwrap()
        .files;
    let paths: Vec<&str> = since_old.iter().map(|f| f.path.as_str()).collect();
    assert_eq!(paths, ["shop/total.go"]);
    assert_eq!(since_old[0].changed_lines, [4]);
    assert_eq!(since_main, [], "HEAD is main: nothing left the base");
}

#[test]
fn the_exclude_paths_drop_a_file() {
    let dir = repository().unwrap();
    let kept = changed_code()
        .read(dir.path(), &Mode::LastCommit, "", &["other/**".to_owned()])
        .unwrap()
        .files;
    let dropped = changed_code()
        .read(dir.path(), &Mode::LastCommit, "", &["shop/**".to_owned()])
        .unwrap()
        .files;
    assert_eq!(kept.len(), 1, "a glob that does not match keeps the file");
    assert_eq!(dropped, []);
}

#[test]
fn the_stdin_text_is_the_diff() {
    let dir = repository().unwrap();
    let diff =
        "--- a/shop/total.go\n+++ b/shop/total.go\n@@ -4 +4 @@\n-\treturn a\n+\treturn a + 1\n";
    let files = changed_code()
        .read(dir.path(), &Mode::Stdin, diff, &[])
        .unwrap()
        .files;
    assert_eq!(files.len(), 1);
    assert_eq!(files[0].changed_lines, [4]);
}

#[test]
fn an_unknown_ref_is_a_failure_naming_it_with_a_hint() {
    let dir = repository().unwrap();
    let failure = changed_code()
        .read(
            dir.path(),
            &Mode::Base {
                base: "develop".into(),
            },
            "",
            &[],
        )
        .unwrap_err();
    assert!(failure.text.contains("develop"), "{}", failure.text);
    assert_ne!(failure.hint, "");
}
