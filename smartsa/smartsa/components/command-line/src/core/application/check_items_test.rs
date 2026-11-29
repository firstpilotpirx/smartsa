use super::check_items;
use crate::core::domain::language_filter::LanguageFilter;
use crate::core::domain::pair::Pair;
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
