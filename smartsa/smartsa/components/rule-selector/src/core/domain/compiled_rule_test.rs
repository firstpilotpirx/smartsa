use regex::Regex;

use super::CompiledRule;
use crate::core::domain::compiled_set::CompiledSet;
use crate::core::domain::line_limit::LineLimit;
use crate::core::domain::piece::Piece;
use crate::core::domain::test_fixtures::{method_piece, method_rule, open_set};

const SHARED: LineLimit = LineLimit { min: 1, max: 100 };
const TWO_LINES: &str = "func Run() {\n}";

#[test]
fn a_rule_of_the_scope_and_language_applies() {
    let piece = method_piece("a.go", "go", "Run", TWO_LINES);
    assert!(method_rule("M01", &["go"]).applies(&piece));
}

#[test]
fn a_rule_of_another_scope_does_not_apply() {
    let piece = method_piece("a.go", "go", "Run", TWO_LINES);
    let rule = CompiledRule {
        scope: "class".into(),
        ..method_rule("M01", &["go"])
    };
    assert!(!rule.applies(&piece));
}

#[test]
fn a_rule_without_the_language_does_not_apply() {
    let piece = method_piece("a.go", "go", "Run", TWO_LINES);
    assert!(!method_rule("M01", &["python"]).applies(&piece));
}

#[test]
fn the_rule_limit_beats_the_shared_one() {
    let piece = method_piece("a.go", "go", "Run", TWO_LINES);
    let rule = CompiledRule {
        lines: Some(LineLimit { min: 3, max: 120 }),
        ..method_rule("M01", &["go"])
    };
    assert!(!rule.fits(&piece, SHARED));
    assert!(method_rule("M01", &["go"]).fits(&piece, SHARED));
}

#[test]
fn the_shared_limit_holds_when_the_rule_has_none() {
    let piece = method_piece("a.go", "go", "Run", TWO_LINES);
    let shared = LineLimit { min: 3, max: 120 };
    assert!(!method_rule("M01", &["go"]).fits(&piece, shared));
}

#[test]
fn the_set_of_the_piece_language_decides_the_patterns() {
    let piece = method_piece("a.go", "go", "Run", TWO_LINES);
    let strict_python = CompiledSet {
        name: Some(Regex::new("^Never").unwrap()),
        ..open_set(&["python"])
    };
    let rule = CompiledRule {
        sets: vec![strict_python, open_set(&["go"])],
        ..method_rule("M01", &[])
    };
    assert!(rule.fits(&piece, SHARED));
}

#[test]
fn a_rule_that_needs_a_message_fits_only_a_piece_with_one() {
    let without = method_piece("a.go", "go", "Run", TWO_LINES);
    let with = Piece {
        has_message: true,
        ..without.clone()
    };
    let rule = CompiledRule {
        needs_message: true,
        ..method_rule("M01", &["go"])
    };
    assert!(!rule.fits(&without, SHARED));
    assert!(rule.fits(&with, SHARED));
}

#[test]
fn a_rule_that_does_not_apply_does_not_fit() {
    let piece = method_piece("a.go", "go", "Run", TWO_LINES);
    assert!(!method_rule("M01", &["python"]).fits(&piece, SHARED));
}
