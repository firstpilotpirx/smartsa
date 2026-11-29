use std::path::{Path, PathBuf};

use super::ReadWorktreeFolder;
use crate::core::application::folder_source::MockFolderSource;
use crate::core::application::repository_root::MockRepositoryRoot;
use crate::core::domain::diff_failure::DiffFailure;

fn listing(root: &'static str, files: &'static [&'static str]) -> MockFolderSource {
    let mut source = MockFolderSource::new();
    source
        .expect_files()
        .withf(move |at, _| at == Path::new(root))
        .returning(move |_, _| Ok(files.iter().map(|f| (*f).to_owned()).collect()));
    source
}

fn unused() -> MockFolderSource {
    let mut source = MockFolderSource::new();
    source.expect_files().never();
    source
}

#[test]
fn a_git_read_lists_under_the_top_level_and_keeps_direct_files_sorted() {
    let mut root = MockRepositoryRoot::new();
    root.expect_top_level()
        .returning(|_| Some(PathBuf::from("/repo")));
    let read = ReadWorktreeFolder::new(
        Box::new(root),
        Box::new(listing(
            "/repo",
            &["a/z.go", "a/sub/x.go", "a/b.go", "c.go"],
        )),
        Box::new(unused()),
    );
    assert_eq!(
        read.read(Path::new("/repo/sub"), "a/", true),
        ["a/b.go", "a/z.go"]
    );
}

#[test]
fn a_ready_diff_read_lists_under_the_run_folder_and_asks_no_git() {
    let mut root = MockRepositoryRoot::new();
    root.expect_top_level().never();
    let read = ReadWorktreeFolder::new(
        Box::new(root),
        Box::new(unused()),
        Box::new(listing("/run", &["main.go", "a/b.go"])),
    );
    assert_eq!(read.read(Path::new("/run"), "", false), ["main.go"]);
}

#[test]
fn no_repository_or_a_failed_listing_gives_nothing() {
    let mut root = MockRepositoryRoot::new();
    root.expect_top_level().returning(|_| None);
    let none = ReadWorktreeFolder::new(Box::new(root), Box::new(unused()), Box::new(unused()));
    assert_eq!(none.read(Path::new("/x"), "a", true), Vec::<String>::new());
    let mut failing = MockFolderSource::new();
    failing
        .expect_files()
        .returning(|_, _| Err(DiffFailure::git_failed("ls-files", "denied")));
    let root = MockRepositoryRoot::new();
    let failed = ReadWorktreeFolder::new(Box::new(root), Box::new(unused()), Box::new(failing));
    assert_eq!(
        failed.read(Path::new("/run"), "a", false),
        Vec::<String>::new()
    );
}
