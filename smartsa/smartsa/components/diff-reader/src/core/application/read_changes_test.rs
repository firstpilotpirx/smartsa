use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use super::{ChangedFiles, ReadChanges};
use crate::core::application::diff_source::MockDiffSource;
use crate::core::application::text_source::MockTextSource;
use crate::core::domain::changed_file::ChangedFile;
use crate::core::domain::diff_failure::DiffFailure;
use crate::core::domain::diff_mode::DiffMode;
use crate::core::domain::revision::Revision;
use crate::core::domain::source_diff::{DiffContent, SourceDiff};

fn root() -> PathBuf {
    PathBuf::from("/repo")
}

fn head() -> Revision {
    Revision::Commit {
        root: root(),
        commit: "HEAD".into(),
    }
}

fn change(path: &str, line: u32) -> String {
    format!(
        "diff --git a/{path} b/{path}\n--- a/{path}\n+++ b/{path}\n@@ -{line} +{line} @@\n-old\n+new\n"
    )
}

fn deletion(path: &str) -> String {
    format!(
        "diff --git a/{path} b/{path}\ndeleted file mode 100644\n--- a/{path}\n+++ /dev/null\n@@ -1 +0,0 @@\n-gone\n"
    )
}

/// A patch answer with no untracked file.
fn patch_only(text: String) -> DiffContent {
    DiffContent::Patch {
        text,
        untracked: Vec::new(),
    }
}

fn git_source(content: DiffContent) -> MockDiffSource {
    let mut source = MockDiffSource::new();
    source.expect_diff().returning(move |_, _| {
        Ok(SourceDiff {
            content: content.clone(),
            revision: head(),
            before: None,
            commits: None,
        })
    });
    source
}

fn unused_source() -> MockDiffSource {
    let mut source = MockDiffSource::new();
    source.expect_diff().never();
    source
}

fn texts(files: &[(&str, &[u8])]) -> MockTextSource {
    let files: BTreeMap<String, Vec<u8>> = files
        .iter()
        .map(|(path, bytes)| ((*path).to_owned(), bytes.to_vec()))
        .collect();
    let mut source = MockTextSource::new();
    source
        .expect_text()
        .returning(move |_, path| Ok(files.get(path).cloned()));
    source
}

fn rename(from: &str, to: &str, line: Option<u32>) -> String {
    let hunk = line.map_or_else(String::new, |line| {
        format!("--- a/{from}\n+++ b/{to}\n@@ -{line} +{line} @@\n-old\n+new\n")
    });
    format!(
        "diff --git a/{from} b/{to}\nsimilarity index 90%\nrename from {from}\nrename to {to}\n{hunk}"
    )
}

fn read(
    git: MockDiffSource,
    patch: MockDiffSource,
    text: MockTextSource,
    mode: &DiffMode,
    exclude: &[&str],
) -> Result<ChangedFiles, DiffFailure> {
    let exclude: Vec<String> = exclude.iter().map(|g| (*g).to_owned()).collect();
    ReadChanges::new(Box::new(git), Box::new(patch), Box::new(text)).read(
        Path::new("/repo"),
        mode,
        &exclude,
    )
}

/// Reads the changes the git source answers, with no ready diff and no exclusion.
fn read_git(content: DiffContent, text: MockTextSource, mode: &DiffMode) -> Vec<ChangedFile> {
    read(git_source(content), unused_source(), text, mode, &[])
        .expect("the changes are read")
        .files
}

fn paths_of(files: &[ChangedFile]) -> Vec<&str> {
    files.iter().map(|f| f.path.as_str()).collect()
}

fn changed(path: &str, text: &str, lines: &[u32]) -> ChangedFile {
    ChangedFile {
        path: path.to_owned(),
        text: text.to_owned(),
        changed_lines: lines.to_vec(),
        whole_file: false,
        before_text: None,
        message: None,
        old_path: None,
    }
}

#[test]
fn a_changed_file_comes_with_its_text_and_lines() {
    let files = read_git(
        patch_only(change("a.go", 2)),
        texts(&[("a.go", b"x\nnew\n")]),
        &DiffMode::LastCommit,
    );
    assert_eq!(files, [changed("a.go", "x\nnew\n", &[2])]);
}

#[test]
fn the_files_are_sorted_by_path() {
    let patch = format!("{}{}", change("b.go", 1), change("a.go", 1));
    let files = read_git(
        patch_only(patch),
        texts(&[("a.go", b"a\n"), ("b.go", b"b\n")]),
        &DiffMode::LastCommit,
    );
    assert_eq!(paths_of(&files), ["a.go", "b.go"]);
}

#[test]
fn excluded_deleted_and_binary_files_are_dropped() {
    let patch = format!(
        "{}{}{}{}Binary files a/logo.png and b/logo.png differ\n",
        change("gen/generated/model.go", 1),
        deletion("Gone.java"),
        change("data.bin", 1),
        change("main.go", 1),
    );
    let files = read(
        git_source(patch_only(patch)),
        unused_source(),
        texts(&[
            ("gen/generated/model.go", b"m\n"),
            ("data.bin", b"\0\x01"),
            ("main.go", b"m\n"),
        ]),
        &DiffMode::LastCommit,
        &["**/generated/**"],
    )
    .expect("the changes are read")
    .files;
    assert_eq!(files, [changed("main.go", "m\n", &[1])]);
}

#[test]
fn a_deleted_file_is_in_the_deleted_paths_and_not_in_the_files() {
    let patch = format!("{}{}", deletion("src/Gone.java"), change("main.go", 1));
    let changes = read(
        git_source(patch_only(patch)),
        unused_source(),
        texts(&[("main.go", b"m\n")]),
        &DiffMode::LastCommit,
        &[],
    )
    .expect("the changes are read");
    assert_eq!(paths_of(&changes.files), ["main.go"]);
    assert_eq!(changes.deleted, ["src/Gone.java"]);
}

#[test]
fn an_excluded_deleted_file_is_in_neither_list() {
    let changes = read(
        git_source(patch_only(deletion("gen/generated/Gone.java"))),
        unused_source(),
        texts(&[]),
        &DiffMode::LastCommit,
        &["**/generated/**"],
    )
    .expect("the changes are read");
    assert!(changes.files.is_empty(), "{changes:?}");
    assert!(changes.deleted.is_empty(), "{changes:?}");
}

#[test]
fn a_renamed_file_keeps_its_old_path() {
    let files = read_git(
        patch_only(rename("old/a.py", "new/a.py", Some(1))),
        texts(&[("new/a.py", b"new\n")]),
        &DiffMode::LastCommit,
    );
    assert_eq!(paths_of(&files), ["new/a.py"]);
    assert_eq!(files[0].old_path.as_deref(), Some("old/a.py"));
    assert_eq!(files[0].changed_lines, [1]);
}

#[test]
fn a_changed_file_that_is_not_renamed_has_no_old_path() {
    let files = read_git(
        patch_only(change("a.go", 1)),
        texts(&[("a.go", b"new\n")]),
        &DiffMode::LastCommit,
    );
    assert_eq!(files[0].old_path, None);
}

#[test]
fn a_pure_rename_reaches_the_run_with_its_old_path_and_no_changed_line() {
    let files = read_git(
        patch_only(rename(
            "src/acme/billing/a.py",
            "src/acme/orders/a.py",
            None,
        )),
        texts(&[("src/acme/orders/a.py", b"x = 1\n")]),
        &DiffMode::LastCommit,
    );
    assert_eq!(paths_of(&files), ["src/acme/orders/a.py"]);
    assert_eq!(files[0].old_path.as_deref(), Some("src/acme/billing/a.py"));
    assert!(files[0].changed_lines.is_empty(), "{files:?}");
}

#[test]
fn every_line_of_a_tracked_file_counts_as_changed() {
    let files = read_git(
        DiffContent::WholeFiles(vec!["a.rs".into()]),
        texts(&[("a.rs", b"fn a() {}\n\nfn b() {}\n")]),
        &DiffMode::AllFiles,
    );
    assert_eq!(
        files,
        [ChangedFile {
            path: "a.rs".into(),
            text: "fn a() {}\n\nfn b() {}\n".into(),
            changed_lines: vec![1, 2, 3],
            whole_file: true,
            before_text: None,
            message: None,
            old_path: None,
        }]
    );
}

#[test]
fn an_untracked_file_counts_every_line_as_changed_and_keeps_diff_pieces() {
    let files = read_git(
        DiffContent::Patch {
            text: change("a.go", 2),
            untracked: vec!["new.py".into()],
        },
        texts(&[
            ("a.go", b"x\nnew\n"),
            ("new.py", b"def a():\n    pass\ndef b():\n    pass\n"),
        ]),
        &DiffMode::Uncommitted,
    );
    assert_eq!(
        files,
        [
            changed("a.go", "x\nnew\n", &[2]),
            changed(
                "new.py",
                "def a():\n    pass\ndef b():\n    pass\n",
                &[1, 2, 3, 4]
            ),
        ]
    );
}

#[test]
fn an_untracked_folder_is_skipped() {
    let files = read_git(
        DiffContent::Patch {
            text: String::new(),
            untracked: vec!["nested/".into(), "new.go".into()],
        },
        texts(&[("new.go", b"n\n")]),
        &DiffMode::Uncommitted,
    );
    assert_eq!(files, [changed("new.go", "n\n", &[1])]);
}

#[test]
fn an_untracked_file_missing_from_the_working_tree_is_skipped() {
    let files = read_git(
        DiffContent::Patch {
            text: String::new(),
            untracked: vec!["gone.go".into(), "new.go".into()],
        },
        texts(&[("new.go", b"n\n")]),
        &DiffMode::Uncommitted,
    );
    assert_eq!(files, [changed("new.go", "n\n", &[1])]);
}

#[test]
fn a_whole_file_missing_from_the_working_tree_is_skipped() {
    let files = read_git(
        DiffContent::WholeFiles(vec!["gone.rs".into(), "a.rs".into()]),
        texts(&[("a.rs", b"fn a() {}\n")]),
        &DiffMode::AllFiles,
    );
    assert_eq!(paths_of(&files), ["a.rs"]);
}

#[test]
fn a_ready_diff_is_read_by_the_patch_source_alone() {
    let mut patch = MockDiffSource::new();
    patch.expect_diff().times(1).returning(|_, _| {
        Ok(SourceDiff {
            content: patch_only(change("a.go", 1)),
            revision: Revision::WorkingTree { root: root() },
            before: None,
            commits: None,
        })
    });
    let mode = DiffMode::Stdin {
        text: change("a.go", 1),
    };
    let files = read(
        unused_source(),
        patch,
        texts(&[("a.go", b"new\n")]),
        &mode,
        &[],
    )
    .expect("the changes are read")
    .files;
    let expected = ChangedFile {
        before_text: Some("old\n".into()),
        ..changed("a.go", "new\n", &[1])
    };
    assert_eq!(files, [expected]);
}

#[test]
fn a_file_missing_from_the_checked_version_fails_naming_it() {
    let failure = read(
        git_source(patch_only(change("src/missing.go", 1))),
        unused_source(),
        texts(&[]),
        &DiffMode::LastCommit,
        &[],
    )
    .expect_err("the file is missing");
    assert!(failure.text.contains("src/missing.go"), "{failure:?}");
}

#[test]
fn a_bad_exclude_glob_fails_before_any_source_is_read() {
    let failure = read(
        unused_source(),
        unused_source(),
        texts(&[]),
        &DiffMode::LastCommit,
        &["src/["],
    )
    .expect_err("the glob is bad");
    assert!(
        failure.text.contains("settings.exclude_paths[0]"),
        "{failure:?}"
    );
}

#[test]
fn a_failed_source_fails_the_read() {
    let mut git = MockDiffSource::new();
    git.expect_diff()
        .returning(|_, _| Err(DiffFailure::unknown_ref("develop")));
    let failure = read(
        git,
        unused_source(),
        texts(&[]),
        &DiffMode::Branch {
            base: "develop".into(),
        },
        &[],
    )
    .expect_err("the ref is unknown");
    assert_eq!(failure, DiffFailure::unknown_ref("develop"));
}
