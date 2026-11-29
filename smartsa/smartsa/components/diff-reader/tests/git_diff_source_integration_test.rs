//! The code before the change and the commit messages of each git mode, over
//! a temp repository, through the real gateway.
#![allow(
    clippy::expect_used,
    clippy::panic,
    clippy::unwrap_used,
    reason = "test code: a failed check is a panic"
)]

use std::fs;
use std::path::Path;
use std::process::Command;

use diff_reader::{ChangedFileView, DiffModeSpec, DiffReaderConfig, DiffRequest};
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

    /// `a.go` committed as `code(1, 1)`, staged as `code(2, 1)` and on the
    /// disk as `code(3, 1)`.
    fn with_staged_and_unstaged() -> Self {
        let repo = Self::new();
        repo.write("a.go", &code(1, 1));
        repo.commit("base");
        repo.write("a.go", &code(2, 1));
        repo.git(&["add", "a.go"]);
        repo.write("a.go", &code(3, 1));
        repo
    }

    /// A feature branch off `main` with two commits that change `a.go` and
    /// one that changes only `b.go`; `main` moves on after the fork.
    fn with_branch() -> Self {
        let repo = Self::new();
        repo.write("a.go", &code(1, 1));
        repo.write("b.go", &code(1, 1));
        repo.commit("base");
        repo.git(&["checkout", "-q", "-b", "feature"]);
        repo.write("a.go", &code(2, 1));
        repo.commit("Return two from First\n\nThe caller needs two.");
        repo.write("b.go", &code(1, 5));
        repo.commit("Change b only");
        repo.write("a.go", &code(2, 3));
        repo.commit("Return three from Second");
        repo.git(&["checkout", "-q", "main"]);
        repo.write("a.go", &code(9, 1));
        repo.commit("main moves on");
        repo.git(&["checkout", "-q", "feature"]);
        repo
    }
}

fn read(repo: &Repo, mode: DiffModeSpec) -> Vec<ChangedFileView> {
    DiffReaderConfig::gateway()
        .read(&DiffRequest {
            cwd: repo.path().to_path_buf(),
            mode,
            exclude_paths: Vec::new(),
        })
        .unwrap_or_else(|error| panic!("the read failed: {} / {}", error.text(), error.hint()))
}

fn file<'a>(files: &'a [ChangedFileView], path: &str) -> &'a ChangedFileView {
    files
        .iter()
        .find(|file| file.path == path)
        .unwrap_or_else(|| panic!("{path} is not listed in {files:?}"))
}

fn branch() -> DiffModeSpec {
    DiffModeSpec::Branch {
        base: "main".into(),
    }
}

// ---- the code before the change, per mode ----

#[test]
fn the_branch_is_compared_with_its_merge_base() {
    let repo = Repo::with_branch();
    let files = read(&repo, branch());
    assert_eq!(file(&files, "a.go").before_text, Some(code(1, 1)));
}

#[test]
fn a_range_is_compared_with_its_first_ref() {
    let repo = Repo::new();
    repo.write("a.go", &code(0, 0));
    let from = repo.commit("base");
    repo.write("a.go", &code(1, 0));
    repo.commit("first");
    repo.write("a.go", &code(1, 2));
    let to = repo.commit("second");
    let files = read(&repo, DiffModeSpec::Range { from, to });
    assert_eq!(file(&files, "a.go").before_text, Some(code(0, 0)));
}

#[test]
fn the_last_commit_is_compared_with_its_parent() {
    let repo = Repo::new();
    repo.write("a.go", &code(1, 1));
    repo.commit("base");
    repo.write("a.go", &code(2, 1));
    repo.commit("change");
    let files = read(&repo, DiffModeSpec::LastCommit);
    assert_eq!(file(&files, "a.go").before_text, Some(code(1, 1)));
}

#[test]
fn the_root_commit_has_no_code_before_it() {
    let repo = Repo::new();
    repo.write("a.go", &code(1, 1));
    repo.commit("root");
    let files = read(&repo, DiffModeSpec::LastCommit);
    assert_eq!(file(&files, "a.go").before_text, None);
}

#[test]
fn uncommitted_changes_are_compared_with_the_last_commit() {
    let repo = Repo::with_staged_and_unstaged();
    let files = read(&repo, DiffModeSpec::Uncommitted);
    assert_eq!(file(&files, "a.go").before_text, Some(code(1, 1)));
}

#[test]
fn staged_changes_are_compared_with_the_last_commit() {
    let repo = Repo::with_staged_and_unstaged();
    let files = read(&repo, DiffModeSpec::Staged);
    assert_eq!(file(&files, "a.go").before_text, Some(code(1, 1)));
}

#[test]
fn unstaged_changes_are_compared_with_the_staged_text() {
    let repo = Repo::with_staged_and_unstaged();
    let files = read(&repo, DiffModeSpec::Unstaged);
    assert_eq!(file(&files, "a.go").before_text, Some(code(2, 1)));
}

#[test]
fn an_untracked_file_has_no_code_before_it() {
    let repo = Repo::new();
    repo.write("a.go", &code(1, 1));
    repo.commit("base");
    repo.write("new.go", &code(1, 1));
    let files = read(&repo, DiffModeSpec::Uncommitted);
    assert_eq!(file(&files, "new.go").before_text, None);
}

#[test]
fn a_new_file_has_no_code_before_it() {
    let repo = Repo::new();
    repo.write("a.go", &code(1, 1));
    repo.commit("base");
    repo.write("new.go", &code(1, 1));
    repo.commit("add new");
    let files = read(&repo, DiffModeSpec::LastCommit);
    assert_eq!(file(&files, "new.go").before_text, None);
}

#[test]
fn a_renamed_file_is_read_at_its_old_path() {
    let repo = Repo::new();
    repo.write("old/a.go", &code(1, 1));
    repo.commit("base");
    fs::remove_file(repo.path().join("old/a.go")).unwrap();
    repo.write("new/a.go", &code(2, 1));
    repo.commit("move and change");
    let files = read(&repo, DiffModeSpec::LastCommit);
    assert_eq!(file(&files, "new/a.go").before_text, Some(code(1, 1)));
}

#[test]
fn every_file_has_no_code_before_it() {
    let repo = Repo::new();
    repo.write("a.go", &code(1, 1));
    repo.commit("base");
    let files = read(&repo, DiffModeSpec::AllFiles);
    assert_eq!(file(&files, "a.go").before_text, None);
}

// ---- the commit messages ----

#[test]
fn the_branch_gives_the_messages_that_touch_the_file_oldest_first() {
    let repo = Repo::with_branch();
    let files = read(&repo, branch());
    assert_eq!(
        file(&files, "a.go").message.as_deref(),
        Some("Return two from First\n\nThe caller needs two.\n\nReturn three from Second")
    );
    assert_eq!(
        file(&files, "b.go").message.as_deref(),
        Some("Change b only")
    );
}

#[test]
fn a_range_gives_the_messages_of_its_commits() {
    let repo = Repo::new();
    repo.write("a.go", &code(0, 0));
    let from = repo.commit("base");
    repo.write("a.go", &code(1, 0));
    repo.commit("first");
    repo.write("a.go", &code(1, 2));
    let to = repo.commit("second");
    repo.write("a.go", &code(3, 3));
    repo.commit("after the range");
    let files = read(&repo, DiffModeSpec::Range { from, to });
    assert_eq!(
        file(&files, "a.go").message.as_deref(),
        Some("first\n\nsecond")
    );
}

#[test]
fn the_last_commit_gives_its_message() {
    let repo = Repo::new();
    repo.write("a.go", &code(1, 1));
    repo.commit("base");
    repo.write("a.go", &code(2, 1));
    repo.commit("Return two\n\nBecause two is right.");
    let files = read(&repo, DiffModeSpec::LastCommit);
    assert_eq!(
        file(&files, "a.go").message.as_deref(),
        Some("Return two\n\nBecause two is right.")
    );
}

#[test]
fn the_root_commit_gives_its_message() {
    let repo = Repo::new();
    repo.write("a.go", &code(1, 1));
    repo.commit("root");
    let files = read(&repo, DiffModeSpec::LastCommit);
    assert_eq!(file(&files, "a.go").message.as_deref(), Some("root"));
}

#[test]
fn the_working_tree_modes_give_no_message() {
    for mode in [
        DiffModeSpec::Uncommitted,
        DiffModeSpec::Staged,
        DiffModeSpec::Unstaged,
    ] {
        let repo = Repo::with_staged_and_unstaged();
        let files = read(&repo, mode.clone());
        assert_eq!(file(&files, "a.go").message, None, "{mode:?}");
    }
}
