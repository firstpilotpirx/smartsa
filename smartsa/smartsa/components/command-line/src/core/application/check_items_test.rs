use super::{check_items, skip_notes};
use crate::core::domain::language_filter::LanguageFilter;
use crate::core::domain::pair::Pair;
use crate::core::domain::pairing::{NoPair, Pairing};
use crate::core::domain::piece::{Piece, PieceFacts};
use crate::core::domain::rule_example::RuleExample;
use crate::core::domain::rule_filter::RuleFilter;
use crate::core::domain::scope::Scope;

fn piece(language: &str) -> Piece {
    Piece {
        path: "src/A.java".into(),
        language: language.into(),
        scope: Scope::Method,
        name: "isValid".into(),
        text: "boolean isValid() {}".into(),
        first_line: 3,
        last_line: 5,
        changed_lines: vec![3],
        facts: PieceFacts::default(),
        before: None,
        message: None,
        short: None,
    }
}

fn example(code: &str) -> RuleExample {
    RuleExample {
        verdict: "ok".into(),
        code: code.into(),
        ..RuleExample::default()
    }
}

fn rule() -> RuleFilter {
    RuleFilter {
        id: "N01".into(),
        language_sets: vec![
            LanguageFilter {
                languages: vec!["go".into()],
                examples: vec![example("func A() {}")],
                ..LanguageFilter::default()
            },
            LanguageFilter {
                languages: vec!["java".into(), "typescript".into()],
                examples: vec![example("void a() {}")],
                ..LanguageFilter::default()
            },
        ],
        ..RuleFilter::default()
    }
}

fn pair() -> Pair {
    Pair {
        piece: 0,
        rule_id: "N01".into(),
        rule_name: String::new(),
        votes: 1,
        pairing: None,
        short: false,
    }
}

#[test]
fn the_examples_come_from_the_set_of_the_piece_language() {
    let items = check_items(&[piece("java")], &[pair()], &[rule()]);

    assert_eq!(items.len(), 1);
    assert_eq!(items[0].examples, vec![example("void a() {}")]);
    assert_eq!(items[0].piece.name, "isValid");
}

#[test]
fn a_pair_of_an_unknown_rule_is_left_out() {
    let mut unknown = pair();
    unknown.rule_id = "X99".into();

    assert_eq!(
        check_items(&[piece("java")], &[unknown], &[rule()]).len(),
        0
    );
}

fn paired(pairing: Pairing) -> Pair {
    Pair {
        pairing: Some(pairing),
        ..pair()
    }
}

#[test]
fn a_pair_with_no_pair_piece_is_left_out() {
    let missing = paired(Pairing::Missing(NoPair::NoPairFile));

    assert_eq!(check_items(&[piece("java")], &[missing], &[rule()]), vec![]);
}

#[test]
fn the_pair_piece_is_in_the_item() {
    let mut tested = piece("java");
    tested.path = "src/B.java".into();
    let found = paired(Pairing::Found(Box::new(tested.clone())));

    let items = check_items(&[piece("java")], &[found], &[rule()]);

    assert_eq!(items.len(), 1);
    assert_eq!(items[0].pair, Some(tested));
}

#[test]
fn a_one_piece_item_has_no_pair_piece() {
    let items = check_items(&[piece("java")], &[pair()], &[rule()]);

    assert_eq!(items[0].pair, None);
}

#[test]
fn a_pair_with_no_pair_piece_gets_a_skip_note() {
    let pairs = [
        pair(),
        paired(Pairing::Missing(NoPair::NoTestedMethod)),
        paired(Pairing::Found(Box::new(piece("java")))),
    ];

    assert_eq!(
        skip_notes(&[piece("java")], &pairs),
        vec!["N01 skipped src/A.java:3 isValid: no tested method".to_owned()]
    );
}
