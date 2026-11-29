//! The git diff and text sources over a temp repository per mode, through
//! the real gateway.
#![allow(
    clippy::expect_used,
    clippy::panic,
    clippy::unwrap_used,
    reason = "test code: a failed check is a panic"
)]

use std::fs;
use std::path::Path;
use std::process::Command;

use diff_reader::{ChangedFileView, DiffError, DiffModeSpec, DiffReaderConfig, DiffRequest};
use tempfile::TempDir;

/// A Go file of two functions; `first` and `second` are their return values.
fn code(first: u32, second: u32) -> String {
    format!(
        "package app\n\nfunc First() int {{\n\treturn {first}\n}}\n\nfunc Second() int {{\n\treturn {second}\n}}\n"
    )
}

/// A temp git repository with invented content.
struct Repo {
    dir: TempDir,
}

impl Repo {
    fn new() -> Self {
        let repo = Self {
            dir: tempfile::tempdir().expect("temp folder"),
        };
        repo.git(&["init", "-q", "-b", "main"]);
        repo.git(&["config", "user.name", "Test User"]);
        repo.git(&["config", "user.email", "test.user@example.invalid"]);
        repo.git(&["config", "commit.gpgsign", "false"]);
        repo
    }

    fn path(&self) -> &Path {
        self.dir.path()
    }

    fn git(&self, args: &[&str]) -> String {
        let output = Command::new("git")
            .arg("-C")
            .arg(self.path())
            .args(args)
            .output()
            .expect("git runs");
        assert!(
            output.status.success(),
            "git {args:?}: {}",
            String::from_utf8_lossy(&output.stderr)
        );
        String::from_utf8(output.stdout).unwrap().trim().to_owned()
    }

    fn write(&self, path: &str, text: &str) {
        let full = self.path().join(path);
        fs::create_dir_all(full.parent().unwrap()).unwrap();
        fs::write(full, text).unwrap();
    }

    fn commit(&self, message: &str) -> String {
        self.git(&["add", "-A"]);
        self.git(&["commit", "-q", "-m", message]);
        self.git(&["rev-parse", "HEAD"])
    }

    /// `staged.go` with a staged change of `First` and `unstaged.go` with an
    /// unstaged change of `First`.
    fn with_staged_and_unstaged() -> Self {
        let repo = Self::new();
        repo.write("staged.go", &code(1, 1));
        repo.write("unstaged.go", &code(1, 1));
        repo.commit("base");
        repo.write("staged.go", &code(2, 1));
        repo.git(&["add", "staged.go"]);
        repo.write("unstaged.go", &code(2, 1));
        repo
    }
}

fn read_in(cwd: &Path, mode: DiffModeSpec) -> Result<Vec<ChangedFileView>, DiffError> {
    DiffReaderConfig::gateway()
        .read(&DiffRequest {
            cwd: cwd.to_path_buf(),
            mode,
            exclude_paths: Vec::new(),
        })
        .map(|changes| changes.files)
}

fn read(repo: &Repo, mode: DiffModeSpec) -> Vec<ChangedFileView> {
    read_in(repo.path(), mode)
        .unwrap_or_else(|error| panic!("the read failed: {} / {}", error.text(), error.hint()))
}

fn summary(files: &[ChangedFileView]) -> Vec<(&str, Vec<u32>)> {
    files
        .iter()
        .map(|file| (file.path.as_str(), file.changed_lines.clone()))
        .collect()
}

#[test]
fn the_branch_is_read_against_its_merge_base_with_the_head_text() {
    let repo = Repo::new();
    repo.write("a.go", &code(1, 1));
    repo.write("b.go", &code(1, 1));
    repo.commit("base");
    repo.git(&["checkout", "-q", "-b", "feature"]);
    repo.write("a.go", &code(2, 1));
    repo.commit("feature change");
    repo.git(&["checkout", "-q", "main"]);
    repo.write("b.go", &code(1, 3));
    repo.commit("main moves on");
    repo.git(&["checkout", "-q", "feature"]);
    repo.write("a.go", &code(2, 7));
    repo.write("b.go", &code(5, 1));

    let files = read(
        &repo,
        DiffModeSpec::Branch {
            base: "main".into(),
        },
    );
    assert_eq!(summary(&files), [("a.go", vec![4])]);
    assert_eq!(files[0].text, code(2, 1));
    assert!(!files[0].whole_file);
}

#[test]
fn a_range_holds_the_commits_after_its_first_ref_with_the_last_text() {
    let repo = Repo::new();
    repo.write("m.go", &code(0, 0));
    repo.write("n.go", &code(0, 0));
    repo.commit("base");
    repo.write("m.go", &code(1, 0));
    let first = repo.commit("first");
    repo.write("m.go", &code(1, 2));
    repo.commit("second");
    repo.write("n.go", &code(3, 0));
    let third = repo.commit("third");
    repo.write("n.go", &code(9, 9));

    let files = read(
        &repo,
        DiffModeSpec::Range {
            from: first,
            to: third,
        },
    );
    assert_eq!(summary(&files), [("m.go", vec![8]), ("n.go", vec![4])]);
    assert_eq!(files[1].text, code(3, 0));
}

#[test]
fn uncommitted_changes_hold_staged_and_unstaged_ones_with_the_disk_text() {
    let repo = Repo::with_staged_and_unstaged();
    let files = read(&repo, DiffModeSpec::Uncommitted);
    assert_eq!(
        summary(&files),
        [("staged.go", vec![4]), ("unstaged.go", vec![4])]
    );
    assert_eq!(files[1].text, code(2, 1));
}

#[test]
fn staged_changes_are_read_alone_with_the_staged_text() {
    let repo = Repo::with_staged_and_unstaged();
    repo.write("staged.go", &code(2, 8));
    let files = read(&repo, DiffModeSpec::Staged);
    assert_eq!(summary(&files), [("staged.go", vec![4])]);
    assert_eq!(files[0].text, code(2, 1));
}

#[test]
fn unstaged_changes_are_read_alone_with_the_disk_text() {
    let repo = Repo::with_staged_and_unstaged();
    let files = read(&repo, DiffModeSpec::Unstaged);
    assert_eq!(summary(&files), [("unstaged.go", vec![4])]);
    assert_eq!(files[0].text, code(2, 1));
}

#[test]
fn the_last_commit_is_read_alone_with_its_text() {
    let repo = Repo::new();
    repo.write("a.go", &code(1, 1));
    repo.write("b.go", &code(1, 1));
    repo.commit("base");
    repo.write("a.go", &code(2, 1));
    repo.commit("change a");
    repo.write("b.go", &code(1, 2));
    repo.commit("change b");
    repo.write("b.go", &code(6, 6));

    let files = read(&repo, DiffModeSpec::LastCommit);
    assert_eq!(summary(&files), [("b.go", vec![8])]);
    assert_eq!(files[0].text, code(1, 2));
}

#[test]
fn the_root_commit_is_read_as_the_last_commit() {
    let repo = Repo::new();
    repo.write("a.go", &code(1, 1));
    repo.commit("root");
    let files = read(&repo, DiffModeSpec::LastCommit);
    assert_eq!(summary(&files), [("a.go", (1..=9).collect())]);
}

#[test]
fn a_removed_line_marks_the_line_above_it() {
    let repo = Repo::new();
    repo.write(
        "a.go",
        "package app\n\nfunc First() {\n\tone()\n\ttwo()\n}\n",
    );
    repo.commit("base");
    repo.write("a.go", "package app\n\nfunc First() {\n\tone()\n}\n");
    repo.commit("remove a line");
    let files = read(&repo, DiffModeSpec::LastCommit);
    assert_eq!(summary(&files), [("a.go", vec![4])]);
}

#[test]
fn every_tracked_file_is_read_whole_from_the_disk() {
    let repo = Repo::new();
    repo.write("a.go", &code(1, 1));
    repo.write("lib/b.go", "package lib\n");
    repo.commit("base");

    let files = read(&repo, DiffModeSpec::AllFiles);
    assert_eq!(
        summary(&files),
        [("a.go", (1..=9).collect()), ("lib/b.go", vec![1])]
    );
    assert!(files.iter().all(|file| file.whole_file));
}

/// A Go file of one function.
const ONE_FUNCTION: &str = "package app\n\nfunc New() int {\n\treturn 1\n}\n";

#[test]
fn an_untracked_file_is_read_with_the_uncommitted_changes() {
    let repo = Repo::new();
    repo.write("a.go", &code(1, 1));
    repo.commit("base");
    repo.write("a.go", &code(2, 1));
    repo.write("new.go", ONE_FUNCTION);

    let files = read(&repo, DiffModeSpec::Uncommitted);
    assert_eq!(
        summary(&files),
        [("a.go", vec![4]), ("new.go", (1..=5).collect())]
    );
    assert_eq!(files[1].text, ONE_FUNCTION);
    assert!(!files[1].whole_file);
}

#[test]
fn an_ignored_untracked_file_is_not_checked() {
    let repo = Repo::new();
    repo.write(".gitignore", "build/\n");
    repo.commit("base");
    repo.write("build/gen.go", ONE_FUNCTION);
    repo.write("src/new.go", ONE_FUNCTION);

    let files = read(&repo, DiffModeSpec::Uncommitted);
    assert_eq!(summary(&files), [("src/new.go", (1..=5).collect())]);
}

#[test]
fn the_unstaged_mode_does_not_check_an_untracked_file() {
    let repo = Repo::new();
    repo.write("a.go", &code(1, 1));
    repo.commit("base");
    repo.write("a.go", &code(2, 1));
    repo.write("new.go", ONE_FUNCTION);

    let files = read(&repo, DiffModeSpec::Unstaged);
    assert_eq!(summary(&files), [("a.go", vec![4])]);
}

#[test]
fn the_staged_mode_does_not_check_an_untracked_file() {
    let repo = Repo::new();
    repo.write("a.go", &code(1, 1));
    repo.commit("base");
    repo.write("a.go", &code(2, 1));
    repo.git(&["add", "a.go"]);
    repo.write("new.go", ONE_FUNCTION);

    let files = read(&repo, DiffModeSpec::Staged);
    assert_eq!(summary(&files), [("a.go", vec![4])]);
}

#[test]
fn the_last_commit_mode_does_not_check_an_untracked_file() {
    let repo = Repo::new();
    repo.write("a.go", &code(1, 1));
    repo.commit("base");
    repo.write("a.go", &code(2, 1));
    repo.commit("change a");
    repo.write("new.go", ONE_FUNCTION);

    let files = read(&repo, DiffModeSpec::LastCommit);
    assert_eq!(summary(&files), [("a.go", vec![4])]);
}

#[test]
fn the_branch_mode_does_not_check_an_untracked_file() {
    let repo = Repo::new();
    repo.write("a.go", &code(1, 1));
    repo.commit("base");
    repo.git(&["checkout", "-q", "-b", "feature"]);
    repo.write("a.go", &code(2, 1));
    repo.commit("feature change");
    repo.write("new.go", ONE_FUNCTION);

    let files = read(
        &repo,
        DiffModeSpec::Branch {
            base: "main".into(),
        },
    );
    assert_eq!(summary(&files), [("a.go", vec![4])]);
}

#[test]
fn every_file_includes_an_untracked_file() {
    let repo = Repo::new();
    repo.write("a.go", &code(1, 1));
    repo.commit("base");
    repo.write("new.go", ONE_FUNCTION);

    let files = read(&repo, DiffModeSpec::AllFiles);
    assert_eq!(
        summary(&files),
        [("a.go", (1..=9).collect()), ("new.go", (1..=5).collect())]
    );
    assert!(files.iter().all(|file| file.whole_file));
}

#[test]
fn every_file_skips_a_file_deleted_from_the_working_tree() {
    let repo = Repo::new();
    repo.write("a.go", &code(1, 1));
    repo.write("b.go", &code(1, 1));
    repo.commit("base");
    fs::remove_file(repo.path().join("b.go")).unwrap();

    let files = read(&repo, DiffModeSpec::AllFiles);
    assert_eq!(summary(&files), [("a.go", (1..=9).collect())]);
}

#[test]
fn paths_start_at_the_repository_root_from_a_subfolder() {
    let repo = Repo::new();
    repo.write("src/app/a.go", &code(1, 1));
    repo.commit("base");
    repo.write("src/app/a.go", &code(2, 1));
    repo.commit("change");
    let files = read_in(&repo.path().join("src"), DiffModeSpec::LastCommit)
        .unwrap_or_else(|error| panic!("{}", error.text()));
    assert_eq!(summary(&files), [("src/app/a.go", vec![4])]);
}

#[test]
fn outside_a_repository_the_read_fails() {
    let dir = tempfile::tempdir().unwrap();
    let error = read_in(dir.path(), DiffModeSpec::LastCommit).expect_err("no repository");
    assert!(
        error.text().contains("not a git repository"),
        "{}",
        error.text()
    );
    assert_ne!(error.hint(), "");
}

#[test]
fn an_unknown_base_fails_naming_it() {
    let repo = Repo::new();
    repo.write("a.go", &code(1, 1));
    repo.commit("base");
    let error = read_in(
        repo.path(),
        DiffModeSpec::Branch {
            base: "develop".into(),
        },
    )
    .expect_err("no develop branch");
    assert!(error.text().contains("develop"), "{}", error.text());
    assert_ne!(error.hint(), "");
}

#[test]
fn an_unknown_range_ref_fails_naming_it() {
    let repo = Repo::new();
    repo.write("a.go", &code(1, 1));
    repo.commit("base");
    let error = read_in(
        repo.path(),
        DiffModeSpec::Range {
            from: "HEAD".into(),
            to: "v9.9.9".into(),
        },
    )
    .expect_err("no such tag");
    assert!(error.text().contains("v9.9.9"), "{}", error.text());
}
