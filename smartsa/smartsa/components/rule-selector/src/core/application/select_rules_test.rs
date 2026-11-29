use super::SelectRules;
use crate::core::domain::compiled_rule::CompiledRule;
use crate::core::domain::line_limit::LineLimit;
use crate::core::domain::pair::Pair;
use crate::core::domain::test_fixtures::{method_piece, method_rule};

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
        }
    );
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
