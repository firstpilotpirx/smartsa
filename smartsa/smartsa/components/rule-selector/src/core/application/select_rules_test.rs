use globset::{Glob, GlobSetBuilder};
use regex::Regex;

use super::SelectRules;
use crate::core::domain::compiled_rule::CompiledRule;
use crate::core::domain::compiled_set::CompiledSet;
use crate::core::domain::decision::Decision;
use crate::core::domain::detector_result::DetectorResult;
use crate::core::domain::line_limit::LineLimit;
use crate::core::domain::pair::Pair;
use crate::core::domain::test_fixtures::{method_piece, method_rule, open_set};

/// A Go rule every detector of which turns away [`strict_piece`].
fn strict_rule() -> CompiledRule {
    let mut globs = GlobSetBuilder::new();
    globs.add(Glob::new("internal/**").unwrap());
    CompiledRule {
        needs_message: true,
        lines: Some(LineLimit { min: 3, max: 120 }),
        sets: vec![CompiledSet {
            paths: Some(globs.build().unwrap()),
            name: Some(Regex::new("^Get").unwrap()),
            body: Some(Regex::new("fetch").unwrap()),
            skip: Some(Regex::new("sync").unwrap()),
            ..open_set(&["go"])
        }],
        ..method_rule("S01", &["go"])
    }
}

/// A one-line Go method without a message, outside `internal/`, that holds `sync`.
fn strict_piece() -> crate::core::domain::piece::Piece {
    method_piece("cmd/a.go", "go", "SaveUser", "sync")
}

fn result_of(rule: CompiledRule) -> DetectorResult {
    let decisions = SelectRules::new(vec![rule], SHARED).explain(&[strict_piece()]);
    assert_eq!(decisions.len(), 1, "{decisions:?}");
    decisions[0].result
}

#[test]
fn the_first_failing_detector_names_the_result_in_the_fixed_order() {
    let mut rule = strict_rule();
    assert_eq!(result_of(rule.clone()), DetectorResult::Message);
    rule.needs_message = false;
    assert_eq!(result_of(rule.clone()), DetectorResult::Paths);
    rule.sets[0].paths = None;
    assert_eq!(result_of(rule.clone()), DetectorResult::Size);
    rule.lines = None;
    assert_eq!(result_of(rule.clone()), DetectorResult::NameRegex);
    rule.sets[0].name = None;
    assert_eq!(result_of(rule.clone()), DetectorResult::BodyRegex);
    rule.sets[0].body = None;
    assert_eq!(result_of(rule.clone()), DetectorResult::SkipIfRegex);
    rule.sets[0].skip = None;
    assert_eq!(result_of(rule), DetectorResult::Asked);
}

#[test]
fn explain_holds_every_applying_pair_in_piece_then_rule_order() {
    let pieces = [
        method_piece("a.go", "go", "Run", "x"),
        method_piece("b.py", "python", "run", "x"),
    ];
    let strict = CompiledRule {
        needs_message: true,
        ..method_rule("R03", &["go"])
    };
    let mut all = rules();
    all.push(strict);
    let decisions = SelectRules::new(all, SHARED).explain(&pieces);
    assert_eq!(
        decisions,
        [
            Decision {
                piece: 0,
                rule_id: "R01".into(),
                result: DetectorResult::Asked
            },
            Decision {
                piece: 0,
                rule_id: "R02".into(),
                result: DetectorResult::Asked
            },
            Decision {
                piece: 0,
                rule_id: "R03".into(),
                result: DetectorResult::Message
            },
            Decision {
                piece: 1,
                rule_id: "P01".into(),
                result: DetectorResult::Asked
            },
        ]
    );
}

#[test]
fn select_keeps_only_the_asked_decisions() {
    let mut all = rules();
    all.push(CompiledRule {
        needs_message: true,
        ..method_rule("R03", &["go"])
    });
    let pieces = [method_piece("a.go", "go", "Run", "x")];
    let select = SelectRules::new(all, SHARED);
    assert_eq!(ids(&select.select(&pieces)), [(0, "R01"), (0, "R02")]);
}

const SHARED: LineLimit = LineLimit { min: 1, max: 100 };

fn rules() -> Vec<CompiledRule> {
    vec![
        method_rule("R01", &["go"]),
        CompiledRule {
            votes: 3,
            ..method_rule("R02", &["go"])
        },
        method_rule("P01", &["python"]),
    ]
}

fn ids(pairs: &[Pair]) -> Vec<(usize, &str)> {
    pairs
        .iter()
        .map(|p| (p.piece, p.rule_id.as_str()))
        .collect()
}

#[test]
fn pairs_come_in_piece_order_then_rule_order() {
    let pieces = [
        method_piece("a.go", "go", "Run", "x"),
        method_piece("b.py", "python", "run", "x"),
        method_piece("c.go", "go", "Stop", "x"),
    ];
    let select = SelectRules::new(rules(), SHARED);
    let pairs = select.select(&pieces);
    assert_eq!(
        ids(&pairs),
        [(0, "R01"), (0, "R02"), (1, "P01"), (2, "R01"), (2, "R02")]
    );
}

#[test]
fn a_pair_carries_the_rule_name_and_votes() {
    let pieces = [method_piece("a.go", "go", "Run", "x")];
    let select = SelectRules::new(rules(), SHARED);
    let pairs = select.select(&pieces);
    assert_eq!(
        pairs[1],
        Pair {
            piece: 0,
            rule_id: "R02".into(),
            rule_name: "rule R02".into(),
            votes: 3,
            short: false,
        }
    );
}

/// A class piece of 300 lines at line 1 whose short form has `short` lines.
fn large_class(short: u32) -> crate::core::domain::piece::Piece {
    crate::core::domain::piece::Piece {
        scope: "class".into(),
        first_line: 1,
        last_line: 300,
        short_lines: Some(short),
        ..method_piece("a.java", "java", "Order", "class Order {}")
    }
}

fn class_rule(max: u32) -> CompiledRule {
    CompiledRule {
        scope: "class".into(),
        lines: Some(LineLimit { min: 1, max }),
        ..method_rule("C01", &["java"])
    }
}

#[test]
fn a_large_class_is_paired_in_its_short_form() {
    let select = SelectRules::new(vec![class_rule(200)], SHARED);
    let pairs = select.select(&[large_class(13)]);
    assert_eq!(pairs.len(), 1, "{pairs:?}");
    assert!(pairs[0].short);
}

#[test]
fn explain_asks_the_short_form_as_select_pairs_it() {
    let select = SelectRules::new(vec![class_rule(200)], SHARED);
    let decisions = select.explain(&[large_class(13)]);
    assert_eq!(decisions.len(), 1, "{decisions:?}");
    assert_eq!(decisions[0].result, DetectorResult::Asked);
    let decisions = SelectRules::new(vec![class_rule(20)], SHARED).explain(&[large_class(41)]);
    assert_eq!(decisions[0].result, DetectorResult::Size);
}

#[test]
fn every_given_rule_that_fits_is_paired() {
    let pieces = [method_piece("a.go", "go", "Run", "x")];
    let select = SelectRules::new(rules(), SHARED);
    assert_eq!(ids(&select.select(&pieces)), [(0, "R01"), (0, "R02")]);
}

#[test]
fn no_rule_gives_no_pair() {
    let pieces = [method_piece("a.go", "go", "Run", "x")];
    let select = SelectRules::new(Vec::new(), SHARED);
    assert_eq!(select.select(&pieces), []);
}
