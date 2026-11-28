use crate::core::domain::check_failure::CheckFailure;
use crate::core::domain::line_limit::LineLimit;
use crate::core::domain::test_fixtures::{language_set, rule};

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
