use std::path::Path;

use super::{PairSources, pair_up};
use crate::core::application::code_cutting::MockCodeCutting;
use crate::core::application::working_tree::MockWorkingTree;
use crate::core::domain::changed_file::ChangedFile;
use crate::core::domain::language_filter::LanguageFilter;
use crate::core::domain::mode::Mode;
use crate::core::domain::pair::Pair;
use crate::core::domain::pairing::{NoPair, Pairing};
use crate::core::domain::piece::{Piece, PieceFacts};
use crate::core::domain::rule_filter::RuleFilter;
use crate::core::domain::scope::Scope;

fn piece(path: &str, name: &str) -> Piece {
    Piece {
        path: path.into(),
        language: "go".into(),
        scope: Scope::Method,
        name: name.into(),
        text: format!("func {name}() {{}}"),
        first_line: 3,
        last_line: 5,
        changed_lines: vec![3],
        facts: PieceFacts::default(),
        before: None,
        message: None,
        short: None,
    }
}

fn rule(id: &str, pair: bool, pair_paths: Option<Vec<String>>) -> RuleFilter {
    RuleFilter {
        id: id.into(),
        votes: 1,
        pair: pair.then(|| "tested_code".to_owned()),
        language_sets: vec![LanguageFilter {
            languages: vec!["go".into()],
            pair_paths,
            ..LanguageFilter::default()
        }],
        ..RuleFilter::default()
    }
}

fn pair(rule_id: &str) -> Pair {
    Pair {
        piece: 0,
        rule_id: rule_id.into(),
        rule_name: String::new(),
        votes: 1,
        pairing: None,
        short: false,
    }
}

fn file(path: &str, changed: Vec<u32>) -> ChangedFile {
    ChangedFile {
        path: path.into(),
        text: "package a\n".into(),
        changed_lines: changed,
        whole_file: false,
        before_text: None,
        message: None,
        old_path: None,
    }
}

fn run(
    pairs: Vec<Pair>,
    files: &[ChangedFile],
    rules: &[RuleFilter],
    cutting: &MockCodeCutting,
    pair_files: &MockWorkingTree,
) -> Vec<Pair> {
    let pieces = [piece("a/a_test.go", "TestA")];
    let sources = PairSources {
        cwd: Path::new("/repo"),
        mode: &Mode::All,
        files,
        pieces: &pieces,
        rules,
    };
    pair_up(pairs, &sources, cutting, pair_files)
}

#[test]
fn a_one_piece_rule_is_not_paired() {
    let cutting = MockCodeCutting::new();
    let pair_files = MockWorkingTree::new();
    let paired = run(
        vec![pair("N01")],
        &[],
        &[rule("N01", false, None)],
        &cutting,
        &pair_files,
    );
    assert_eq!(paired[0].pairing, None);
}

#[test]
fn a_changed_pair_file_comes_first_and_gives_the_tested_method() {
    let mut cutting = MockCodeCutting::new();
    cutting
        .expect_pair_candidates()
        .returning(|_, _, _| vec!["a/a.go".into()]);
    cutting
        .expect_tested_piece()
        .withf(|_, file| file.path == "a/a.go" && file.changed_lines == [2])
        .returning(|_, _| Some(piece("a/a.go", "A")));
    let mut pair_files = MockWorkingTree::new();
    pair_files.expect_read().never();
    let paired = run(
        vec![pair("T17")],
        &[file("a/a.go", vec![2])],
        &[rule("T17", true, None)],
        &cutting,
        &pair_files,
    );
    assert_eq!(
        paired[0].pairing,
        Some(Pairing::Found(Box::new(piece("a/a.go", "A"))))
    );
}

#[test]
fn the_first_working_tree_candidate_that_exists_has_no_changed_lines() {
    let mut cutting = MockCodeCutting::new();
    cutting
        .expect_pair_candidates()
        .withf(|path, language, patterns| {
            path == "a/a_test.go"
                && language == "go"
                && patterns.as_deref() == Some(&["{dir}/{stem}.go".to_owned()][..])
        })
        .returning(|_, _, _| vec!["a/x.go".into(), "a/a.go".into()]);
    cutting
        .expect_tested_piece()
        .withf(|_, file| file.path == "a/a.go" && file.changed_lines.is_empty())
        .returning(|_, _| None);
    let mut pair_files = MockWorkingTree::new();
    pair_files
        .expect_read()
        .returning(|_, _, path| (path == "a/a.go").then(|| "package a\n".to_owned()));
    let paired = run(
        vec![pair("T17")],
        &[],
        &[rule("T17", true, Some(vec!["{dir}/{stem}.go".into()]))],
        &cutting,
        &pair_files,
    );
    assert_eq!(
        paired[0].pairing,
        Some(Pairing::Missing(NoPair::NoTestedMethod))
    );
}

#[test]
fn no_candidate_file_is_no_pair_file_and_a_piece_is_paired_once() {
    let mut cutting = MockCodeCutting::new();
    cutting
        .expect_pair_candidates()
        .times(1)
        .returning(|_, _, _| vec!["a/a.go".into()]);
    let mut pair_files = MockWorkingTree::new();
    pair_files.expect_read().times(1).returning(|_, _, _| None);
    let paired = run(
        vec![pair("T17"), pair("T18")],
        &[],
        &[rule("T17", true, None), rule("T18", true, None)],
        &cutting,
        &pair_files,
    );
    for pair in &paired {
        assert_eq!(pair.pairing, Some(Pairing::Missing(NoPair::NoPairFile)));
    }
}
