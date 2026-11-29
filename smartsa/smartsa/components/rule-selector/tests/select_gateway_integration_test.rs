//! The primary select gateway, called in process over the real core.
#![allow(clippy::unwrap_used, reason = "test code: a failed call is a panic")]

use rule_selector::{
    LanguageSetSpec, LineLimitSpec, PairView, PieceSpec, RuleSelectorConfig, RuleSpec,
    SelectRequest,
};

fn rule(id: &str, votes: u32, set: LanguageSetSpec) -> RuleSpec {
    RuleSpec {
        id: id.into(),
        name: format!("Rule {id}"),
        scope: "method".into(),
        lines: None,
        votes,
        needs_message: false,
        language_sets: vec![set],
    }
}

fn go_set() -> LanguageSetSpec {
    LanguageSetSpec {
        languages: vec!["go".into()],
        ..LanguageSetSpec::default()
    }
}

fn piece(path: &str, name: &str) -> PieceSpec {
    PieceSpec {
        path: path.into(),
        language: "go".into(),
        scope: "method".into(),
        name: name.into(),
        text: format!("func {name}() {{\n}}"),
        first_line: 3,
        last_line: 4,
        has_message: false,
        short_lines: None,
    }
}

fn request(rules: Vec<RuleSpec>) -> SelectRequest {
    SelectRequest {
        rules,
        lines: LineLimitSpec { min: 1, max: 100 },
    }
}

#[test]
fn a_pair_view_names_its_piece_rule_and_votes() {
    let gateway = RuleSelectorConfig::gateway(&request(vec![rule("R01", 3, go_set())])).unwrap();
    let pairs = gateway.select(&[piece("a.go", "Run")]);
    assert_eq!(
        pairs,
        [PairView {
            piece: 0,
            rule_id: "R01".into(),
            rule_name: "Rule R01".into(),
            votes: 3,
            short: false,
        }]
    );
}

#[test]
fn empty_paths_hold_any_file() {
    let set = LanguageSetSpec {
        paths: Some(Vec::new()),
        ..go_set()
    };
    let gateway = RuleSelectorConfig::gateway(&request(vec![rule("R01", 1, set)])).unwrap();
    assert_eq!(gateway.select(&[piece("cmd/a.go", "Run")]).len(), 1);
}

#[test]
fn a_bad_glob_names_the_rule_and_its_paths_key() {
    let set = LanguageSetSpec {
        paths: Some(vec!["cmd/**".into(), "src/[a".into()]),
        ..go_set()
    };
    let error = RuleSelectorConfig::gateway(&request(vec![
        rule("R01", 1, go_set()),
        rule("R02", 1, set),
    ]))
    .unwrap_err();
    assert!(
        error.text().contains("rule R02")
            && error.text().contains("rules.R02.language_sets[0].paths[1]"),
        "{}",
        error.text()
    );
    assert_ne!(error.hint(), "");
}
