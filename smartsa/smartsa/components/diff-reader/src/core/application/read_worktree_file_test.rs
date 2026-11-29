#![allow(clippy::unwrap_used, reason = "test code: a failed check is a panic")]

use std::path::{Path, PathBuf};

use super::ReadWorktreeFile;
use crate::core::application::repository_root::MockRepositoryRoot;
use crate::core::application::text_source::MockTextSource;
use crate::core::domain::diff_failure::DiffFailure;
use crate::core::domain::revision::Revision;

fn text_at(root: &'static str, bytes: Option<&'static [u8]>) -> MockTextSource {
    let mut text = MockTextSource::new();
    text.expect_text()
        .withf(move |revision, path| {
            *revision
                == Revision::WorkingTree {
                    root: PathBuf::from(root),
                }
                && path == "a/b.go"
        })
        .returning(move |_, _| Ok(bytes.map(<[u8]>::to_vec)));
    text
}

#[test]
fn a_git_read_starts_at_the_top_level() {
    let mut root = MockRepositoryRoot::new();
    root.expect_top_level()
        .returning(|_| Some(PathBuf::from("/repo")));
    let read = ReadWorktreeFile::new(Box::new(root), Box::new(text_at("/repo", Some(b"x\n"))));
    assert_eq!(
        read.read(Path::new("/repo/sub"), "a/b.go", true).as_deref(),
        Some("x\n")
    );
}

#[test]
fn a_ready_diff_read_starts_at_the_run_folder_and_asks_no_git() {
    let mut root = MockRepositoryRoot::new();
    root.expect_top_level().never();
    let read = ReadWorktreeFile::new(Box::new(root), Box::new(text_at("/run", Some(b"y\n"))));
    assert_eq!(
        read.read(Path::new("/run"), "a/b.go", false).as_deref(),
        Some("y\n")
    );
}

#[test]
fn no_repository_gives_none() {
    let mut root = MockRepositoryRoot::new();
    root.expect_top_level().returning(|_| None);
    let read = ReadWorktreeFile::new(Box::new(root), Box::new(MockTextSource::new()));
    assert_eq!(read.read(Path::new("/x"), "a/b.go", true), None);
}

#[test]
fn a_missing_binary_or_unreadable_file_gives_none() {
    let root = || {
        let mut root = MockRepositoryRoot::new();
        root.expect_top_level().never();
        Box::new(root)
    };
    let missing = ReadWorktreeFile::new(root(), Box::new(text_at("/run", None)));
    assert_eq!(missing.read(Path::new("/run"), "a/b.go", false), None);
    let binary = ReadWorktreeFile::new(root(), Box::new(text_at("/run", Some(&[0xff, 0x00]))));
    assert_eq!(binary.read(Path::new("/run"), "a/b.go", false), None);
    let mut failing = MockTextSource::new();
    failing
        .expect_text()
        .returning(|_, _| Err(DiffFailure::git_failed("read a/b.go", "denied")));
    let unreadable = ReadWorktreeFile::new(root(), Box::new(failing));
    assert_eq!(unreadable.read(Path::new("/run"), "a/b.go", false), None);
}
