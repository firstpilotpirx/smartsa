//! The secondary select gateway against the real Rule selector gateway,
//! over invented pieces and rules in memory.

use command_line::GatewayRuleSelection;
use command_line::core::application::rule_choice::RuleChoice;
use command_line::core::application::rule_selection::RuleSelection;
use command_line::core::domain::language_filter::LanguageFilter;
use command_line::core::domain::line_limit::LineLimit;
use command_line::core::domain::pair::Pair;
use command_line::core::domain::piece::{Piece, PieceFacts};
use command_line::core::domain::rule_filter::RuleFilter;
use command_line::core::domain::scope::Scope;

fn piece(name: &str) -> Piece {
    Piece {
        path: "shop/user.go".into(),
        language: "go".into(),
        scope: Scope::Method,
        name: name.into(),
        text: format!("func {name}() {{\n\treturn\n}}\n"),
        first_line: 3,
        last_line: 5,
        changed_lines: vec![4],
        facts: PieceFacts::default(),
    }
}

fn rule(id: &str, votes: u32, name_regex: Option<&str>) -> RuleFilter {
    RuleFilter {
        id: id.into(),
        name: format!("rule {id}"),
        enabled: true,
        scope: "method".into(),
        lines: None,
        votes,
        language_sets: vec![LanguageFilter {
            languages: vec!["go".into()],
            name_regex: name_regex.map(str::to_owned),
            ..LanguageFilter::default()
        }],
        ..RuleFilter::default()
    }
}

fn choice(rules: Vec<RuleFilter>) -> RuleChoice {
    RuleChoice {
        rules,
        lines: LineLimit { min: 1, max: 120 },
        only_rules: Vec::new(),
        skip_rules: Vec::new(),
    }
}

#[test]
fn the_rules_that_fit_are_paired_in_piece_then_rule_order() {
    let pieces = [piece("GetUser"), piece("SaveUser")];
    let pairs = GatewayRuleSelection::new()
        .select(
            &choice(vec![rule("N01", 1, Some("^Get")), rule("D01", 3, None)]),
            &pieces,
        )
        .unwrap();
    let pair = |piece: usize, id: &str, votes: u32| Pair {
        piece,
        rule_id: id.into(),
        rule_name: format!("rule {id}"),
        votes,
    };
    assert_eq!(
        pairs,
        [pair(0, "N01", 1), pair(0, "D01", 3), pair(1, "D01", 3)]
    );
}

#[test]
fn the_only_and_skip_lists_reach_the_selector() {
    let pieces = [piece("GetUser")];
    let mut chosen = choice(vec![rule("N01", 1, None), rule("D01", 1, None)]);
    chosen.only_rules = vec!["N01".into(), "D01".into()];
    chosen.skip_rules = vec!["N01".into()];
    let pairs = GatewayRuleSelection::new()
        .select(&chosen, &pieces)
        .unwrap();
    let ids: Vec<&str> = pairs.iter().map(|p| p.rule_id.as_str()).collect();
    assert_eq!(ids, ["D01"]);
}

#[test]
fn a_bad_regex_is_a_failure_naming_the_rule_and_key() {
    let failure = GatewayRuleSelection::new()
        .select(
            &choice(vec![rule("N01", 1, Some("(unclosed"))]),
            &[piece("GetUser")],
        )
        .unwrap_err();
    assert!(failure.text.contains("N01"), "{}", failure.text);
    assert!(
        failure
            .text
            .contains("rules.N01.language_sets[0].name_regex"),
        "{}",
        failure.text
    );
    assert_ne!(failure.hint, "");
}
