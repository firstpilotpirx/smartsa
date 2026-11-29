use std::path::{Path, PathBuf};

use super::ReadTopCommit;
use crate::core::application::repository_root::MockRepositoryRoot;
use crate::core::domain::diff_mode::DiffMode;

fn root_naming(expected: &'static str) -> MockRepositoryRoot {
    let mut root = MockRepositoryRoot::new();
    root.expect_commit()
        .withf(move |cwd, name| cwd == Path::new("/repo") && name == expected)
        .returning(|_, name| Some(format!("sha-of-{name}")));
    root
}

#[test]
fn a_range_is_topped_by_its_to_ref() {
    let read = ReadTopCommit::new(Box::new(root_naming("feature")));
    let mode = DiffMode::Range {
        from: "main".into(),
        to: "feature".into(),
    };
    assert_eq!(
        read.read(Path::new("/repo"), &mode),
        Some("sha-of-feature".to_owned())
    );
}

#[test]
fn the_other_git_modes_are_topped_by_head() {
    for mode in [
        DiffMode::Branch {
            base: "main".into(),
        },
        DiffMode::Uncommitted,
        DiffMode::Staged,
        DiffMode::Unstaged,
        DiffMode::LastCommit,
        DiffMode::AllFiles,
    ] {
        let read = ReadTopCommit::new(Box::new(root_naming("HEAD")));
        assert_eq!(
            read.read(Path::new("/repo"), &mode),
            Some("sha-of-HEAD".to_owned()),
            "{mode:?}"
        );
    }
}

#[test]
fn a_ready_diff_has_no_commit() {
    for mode in [
        DiffMode::DiffFile {
            path: PathBuf::from("a.diff"),
        },
        DiffMode::Stdin {
            text: String::new(),
        },
    ] {
        let read = ReadTopCommit::new(Box::new(MockRepositoryRoot::new()));
        assert_eq!(read.read(Path::new("/repo"), &mode), None, "{mode:?}");
    }
}
