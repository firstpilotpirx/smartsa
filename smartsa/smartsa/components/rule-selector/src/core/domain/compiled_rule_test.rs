use regex::Regex;

use super::CompiledRule;
use crate::core::domain::compiled_set::CompiledSet;
use crate::core::domain::line_limit::LineLimit;
use crate::core::domain::detector_result::DetectorResult;
use crate::core::domain::piece::Piece;
use crate::core::domain::piece_form::PieceForm;
use crate::core::domain::test_fixtures::{method_piece, method_rule, open_set};

const SHARED: LineLimit = LineLimit { min: 1, max: 100 };

/// A Java class piece of `lines` lines at line 1 with a short form of `short` lines.
fn class_piece(lines: u32, short: Option<u32>) -> Piece {
    Piece {
        scope: "class".into(),
        first_line: 1,
        last_line: lines,
        short_lines: short,
        ..method_piece("a.java", "java", "Order", "class Order {}")
    }
}

/// A Java class rule with the size limit 1 to `max`.
fn class_rule(max: u32) -> CompiledRule {
    CompiledRule {
        scope: "class".into(),
        lines: Some(LineLimit { min: 1, max }),
        ..method_rule("C01", &["java"])
    }
}

#[test]
fn a_class_over_the_limit_is_asked_in_its_short_form_within_it() {
    assert_eq!(
        class_rule(200).detect_form(&class_piece(300, Some(13)), SHARED),
        Some((DetectorResult::Asked, PieceForm::Short))
    );
}

#[test]
fn a_short_form_over_the_limit_is_turned_away_by_size() {
    assert_eq!(
        class_rule(20).detect_form(&class_piece(300, Some(41)), SHARED),
        Some((DetectorResult::Size, PieceForm::Full))
    );
}

#[test]
fn a_method_over_the_limit_has_no_short_form_to_fall_back_to() {
    let piece = Piece {
        first_line: 1,
        last_line: 300,
        ..method_piece("a.go", "go", "Run", TWO_LINES)
    };
    assert_eq!(
        method_rule("M01", &["go"]).detect_form(&piece, SHARED),
        Some((DetectorResult::Size, PieceForm::Full))
    );
}

#[test]
fn a_class_within_the_limit_is_asked_in_full() {
    assert_eq!(
        class_rule(200).detect_form(&class_piece(150, Some(13)), SHARED),
        Some((DetectorResult::Asked, PieceForm::Full))
    );
}

#[test]
fn the_regexes_still_run_on_a_short_form_pair() {
    let rule = CompiledRule {
        sets: vec![CompiledSet {
            name: Some(Regex::new("^Never").unwrap()),
            ..open_set(&["java"])
        }],
        ..class_rule(200)
    };
    assert_eq!(
        rule.detect(&class_piece(300, Some(13)), SHARED),
        Some(DetectorResult::NameRegex)
    );
}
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
