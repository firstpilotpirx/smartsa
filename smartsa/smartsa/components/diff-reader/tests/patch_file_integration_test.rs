//! The ready-diff source over a temp folder that is not a git repository,
//! through the real gateway: paths start at the current folder, no git runs.
#![allow(
    clippy::expect_used,
    clippy::panic,
    clippy::unwrap_used,
    reason = "test code: a failed check is a panic"
)]

use std::fs;
use std::path::{Path, PathBuf};

use diff_reader::{ChangedFileView, DiffError, DiffModeSpec, DiffReaderConfig, DiffRequest};
use tempfile::TempDir;

const CODE: &str = "package app\n\nfunc First() int {\n\treturn 2\n}\n";
/// `CODE` before the diff of `patch`.
const OLD_CODE: &str = "package app\n\nfunc First() int {\n\treturn 1\n}\n";

fn patch(path: &str) -> String {
    format!("--- a/{path}\n+++ b/{path}\n@@ -4 +4 @@\n-\treturn 1\n+\treturn 2\n")
}

/// A plain folder holding `src/app.go`.
fn folder() -> TempDir {
    let dir = tempfile::tempdir().unwrap();
    fs::create_dir_all(dir.path().join("src")).unwrap();
    fs::write(dir.path().join("src/app.go"), CODE).unwrap();
    dir
}

fn read(cwd: &Path, mode: DiffModeSpec) -> Result<Vec<ChangedFileView>, DiffError> {
    DiffReaderConfig::gateway()
        .read(&DiffRequest {
            cwd: cwd.to_path_buf(),
            mode,
            exclude_paths: Vec::new(),
        })
        .map(|changes| changes.files)
}

fn assert_app_changed(result: Result<Vec<ChangedFileView>, DiffError>) {
    let files = result.unwrap_or_else(|error| panic!("{} / {}", error.text(), error.hint()));
    assert_eq!(
        files,
        [ChangedFileView {
            path: "src/app.go".into(),
            text: CODE.into(),
            changed_lines: vec![4],
            whole_file: false,
            before_text: Some(OLD_CODE.into()),
            message: None,
            old_path: None,
        }]
    );
}

#[test]
fn a_diff_file_is_read_outside_a_repository() {
    let dir = folder();
    let diff = dir.path().join("change.diff");
    fs::write(&diff, patch("src/app.go")).unwrap();
    assert_app_changed(read(dir.path(), DiffModeSpec::DiffFile(diff)));
}

#[test]
fn a_relative_diff_file_starts_at_the_current_folder() {
    let dir = folder();
    fs::write(dir.path().join("change.diff"), patch("src/app.go")).unwrap();
    assert_app_changed(read(
        dir.path(),
        DiffModeSpec::DiffFile(PathBuf::from("change.diff")),
    ));
}

#[test]
fn the_standard_input_text_is_read_outside_a_repository() {
    let dir = folder();
    assert_app_changed(read(dir.path(), DiffModeSpec::Stdin(patch("src/app.go"))));
}

#[test]
fn a_diff_naming_a_missing_file_fails_naming_the_file() {
    let dir = folder();
    let error = read(dir.path(), DiffModeSpec::Stdin(patch("src/missing.go")))
        .expect_err("the file is missing");
    assert!(error.text().contains("src/missing.go"), "{}", error.text());
    assert_ne!(error.hint(), "");
}

#[test]
fn a_missing_diff_file_fails_naming_it() {
    let dir = folder();
    let error = read(
        dir.path(),
        DiffModeSpec::DiffFile(PathBuf::from("nope.diff")),
    )
    .expect_err("no diff file");
    assert!(error.text().contains("nope.diff"), "{}", error.text());
}
