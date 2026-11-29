use crate::core::domain::check_failure::CheckFailure;
use crate::core::domain::line_limit::LineLimit;
use crate::core::domain::pair_kind::PairKind;
use crate::core::domain::scope::Scope;
use crate::core::domain::test_fixtures::{language_set, rule};

#[test]
fn a_two_file_method_rule_with_pair_paths_passes() {
    let mut checked = rule("P01");
    checked.pair = Some(PairKind::TestedCode);
    checked.language_sets[0].pair_paths = Some(vec!["{dir}/{stem}.go".into()]);
    assert_eq!(checked.check(), Ok(()));
}

#[test]
fn a_two_file_rule_of_the_file_scope_fails_at_its_pair() {
    let mut checked = rule("P01");
    checked.pair = Some(PairKind::TestedCode);
    checked.scope = Scope::File;
    let failure = checked.check().unwrap_err();
    assert_eq!(
        failure,
        CheckFailure::PairNeedsMethodScope {
            scope: "file".into(),
            key: failure.key().clone(),
        }
    );
    assert_eq!(failure.key().to_string(), "rules.P01.pair");
}

#[test]
fn pair_paths_in_a_one_piece_rule_fail_at_that_set() {
    let mut checked = rule("P01");
    checked.language_sets = vec![language_set(&["java"]), language_set(&["go"])];
    checked.language_sets[1].pair_paths = Some(vec!["{dir}/{stem}.go".into()]);
    let failure = checked.check().unwrap_err();
    assert!(matches!(failure, CheckFailure::PairPathsWithoutPair { .. }));
    assert_eq!(
        failure.key().to_string(),
        "rules.P01.language_sets[1].pair_paths"
    );
}

#[test]
fn a_rule_with_one_vote_and_distinct_languages_passes() {
    let mut checked = rule("N01");
    checked.language_sets = vec![language_set(&["java", "typescript"]), language_set(&["go"])];
    assert_eq!(checked.check(), Ok(()));
}

#[test]
fn a_language_in_two_sets_fails_at_the_second_set() {
    let mut checked = rule("N01");
    checked.language_sets = vec![
        language_set(&["java", "typescript"]),
        language_set(&["java"]),
    ];
    let failure = checked.check().unwrap_err();
    match failure {
        CheckFailure::LanguageInTwoSets {
            rule,
            language,
            key,
        } => {
            assert_eq!(rule, "N01");
            assert_eq!(language, "java");
            assert_eq!(key.to_string(), "rules.N01.language_sets[1].languages");
        }
        other => panic!("expected LanguageInTwoSets, got {other:?}"),
    }
}

#[test]
fn zero_votes_fail() {
    let mut checked = rule("N01");
    checked.votes = 0;
    let failure = checked.check().unwrap_err();
    assert!(matches!(failure, CheckFailure::VotesBelowOne { .. }));
    assert_eq!(failure.key().to_string(), "rules.N01.votes");
}

#[test]
fn rule_lines_with_min_above_max_fail() {
    let mut checked = rule("D01");
    checked.lines = Some(LineLimit { min: 50, max: 10 });
    let failure = checked.check().unwrap_err();
    assert!(matches!(failure, CheckFailure::LinesMinAboveMax { .. }));
    assert_eq!(failure.key().to_string(), "rules.D01.lines.min");
}
