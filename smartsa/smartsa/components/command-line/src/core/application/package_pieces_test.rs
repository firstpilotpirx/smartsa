use std::path::Path;

use super::{PackageSources, package_pieces};
use crate::core::application::code_cutting::MockCodeCutting;
use crate::core::application::working_tree::MockWorkingTree;
use crate::core::domain::changed_file::ChangedFile;
use crate::core::domain::mode::Mode;
use crate::core::domain::piece::{Piece, PieceFacts};
use crate::core::domain::scope::Scope;

fn file(path: &str, text: &str) -> ChangedFile {
    ChangedFile {
        path: path.into(),
        text: text.into(),
        changed_lines: vec![1],
        ..ChangedFile::default()
    }
}

/// A cutter that knows Java and Go by extension and builds a package piece
/// whose text names the files it got, `path: text` per line.
fn cutting() -> MockCodeCutting {
    let mut cutting = MockCodeCutting::new();
    cutting.expect_code_language().returning(|path| {
        match path.rsplit_once('.').map(|(_, extension)| extension) {
            Some("java") => Some("java".to_owned()),
            Some("go") => Some("go".to_owned()),
            _ => None,
        }
    });
    cutting.expect_package_piece().returning(|folder, files| {
        Some(Piece {
            path: format!("{folder}/"),
            language: String::new(),
            scope: Scope::Package,
            name: folder.to_owned(),
            text: files
                .iter()
                .map(|file| format!("{}: {}", file.path, file.text))
                .collect::<Vec<_>>()
                .join("\n"),
            first_line: 1,
            last_line: 1,
            changed_lines: Vec::new(),
            facts: PieceFacts::default(),
            before: None,
            message: None,
            short: None,
        })
    });
    cutting
}

/// A working tree whose folders list `listing` and whose files read as
/// `tree text`.
fn tree(listing: &'static [(&'static str, &'static [&'static str])]) -> MockWorkingTree {
    let mut tree = MockWorkingTree::new();
    tree.expect_list().returning(move |_, _, folder, _| {
        listing
            .iter()
            .find(|(name, _)| *name == folder)
            .map(|(_, files)| files.iter().map(|path| (*path).to_owned()).collect())
            .unwrap_or_default()
    });
    tree.expect_read()
        .returning(|_, _, _| Some("tree text".to_owned()));
    tree
}

fn pieces(
    files: &[ChangedFile],
    deleted: &[String],
    cutting: &MockCodeCutting,
    tree: &MockWorkingTree,
) -> Vec<(String, String)> {
    let sources = PackageSources {
        cwd: Path::new("/repo"),
        mode: &Mode::Uncommitted,
        files,
        deleted,
        exclude_paths: &[],
    };
    package_pieces(&sources, cutting, tree)
        .into_iter()
        .map(|piece| (piece.path, piece.text))
        .collect()
}

#[test]
fn a_changed_file_gives_the_package_piece_of_its_folder() {
    let files = [file("src/billing/Invoice.java", "run text")];
    let tree = tree(&[(
        "src/billing",
        &["src/billing/Invoice.java", "src/billing/Ledger.java"],
    )]);
    assert_eq!(
        pieces(&files, &[], &cutting(), &tree),
        vec![(
            "src/billing/".to_owned(),
            "src/billing/Invoice.java: run text\nsrc/billing/Ledger.java: tree text".to_owned()
        )]
    );
}

#[test]
fn files_of_another_language_are_left_out_of_the_package_piece() {
    let files = [file("src/billing/Invoice.java", "run text")];
    let tree = tree(&[(
        "src/billing",
        &[
            "src/billing/Invoice.java",
            "src/billing/build.yaml",
            "src/billing/tool.go",
        ],
    )]);
    assert_eq!(
        pieces(&files, &[], &cutting(), &tree),
        vec![(
            "src/billing/".to_owned(),
            "src/billing/Invoice.java: run text".to_owned()
        )]
    );
}

#[test]
fn a_deleted_file_gives_the_package_piece_of_its_folder() {
    let deleted = ["src/billing/Old.java".to_owned()];
    let tree = tree(&[("src/billing", &["src/billing/Ledger.java"])]);
    assert_eq!(
        pieces(&[], &deleted, &cutting(), &tree),
        vec![(
            "src/billing/".to_owned(),
            "src/billing/Ledger.java: tree text".to_owned()
        )]
    );
}

#[test]
fn a_moved_file_gives_the_package_pieces_of_both_folders() {
    let moved = ChangedFile {
        old_path: Some("src/old/Invoice.java".to_owned()),
        ..file("src/new/Invoice.java", "run text")
    };
    let tree = tree(&[
        ("src/new", &["src/new/Invoice.java"]),
        ("src/old", &["src/old/Ledger.java"]),
    ]);
    let paths: Vec<String> = pieces(&[moved], &[], &cutting(), &tree)
        .into_iter()
        .map(|(path, _)| path)
        .collect();
    assert_eq!(paths, vec!["src/new/".to_owned(), "src/old/".to_owned()]);
}

#[test]
fn two_files_of_one_folder_give_one_package_piece() {
    let files = [
        file("src/billing/Invoice.java", "a"),
        file("src/billing/Ledger.java", "b"),
    ];
    let tree = tree(&[(
        "src/billing",
        &["src/billing/Invoice.java", "src/billing/Ledger.java"],
    )]);
    assert_eq!(pieces(&files, &[], &cutting(), &tree).len(), 1);
}

#[test]
fn a_config_file_gives_no_package_piece() {
    let files = [file("config/app.yaml", "name: shop")];
    let mut tree = MockWorkingTree::new();
    tree.expect_list().never();
    assert_eq!(pieces(&files, &[], &cutting(), &tree), Vec::new());
}

#[test]
fn the_folder_is_listed_with_the_exclude_globs() {
    let files = [file("Main.go", "package main")];
    let excludes = vec!["**/gen.go".to_owned()];
    let mut tree = MockWorkingTree::new();
    tree.expect_list()
        .withf(|cwd, mode, folder, exclude_paths| {
            cwd == Path::new("/repo")
                && *mode == Mode::Uncommitted
                && folder.is_empty()
                && exclude_paths == ["**/gen.go".to_owned()]
        })
        .returning(|_, _, _, _| vec!["Main.go".to_owned()]);
    let sources = PackageSources {
        cwd: Path::new("/repo"),
        mode: &Mode::Uncommitted,
        files: &files,
        deleted: &[],
        exclude_paths: &excludes,
    };
    let built = package_pieces(&sources, &cutting(), &tree);
    assert_eq!(built.len(), 1);
}
