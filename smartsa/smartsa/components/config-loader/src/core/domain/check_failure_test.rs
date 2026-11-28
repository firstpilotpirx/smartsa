use super::CheckFailure;
use crate::core::domain::key_path::KeyPath;

#[test]
fn votes_below_one_says_votes_must_be_one_or_more() {
    let failure = CheckFailure::VotesBelowOne {
        key: KeyPath::root().key("rules").key("N01").key("votes"),
    };
    assert_eq!(failure.what(), "votes must be 1 or more");
    assert_eq!(failure.key().to_string(), "rules.N01.votes");
}

#[test]
fn lines_min_above_max_says_so() {
    let failure = CheckFailure::LinesMinAboveMax {
        key: KeyPath::root().key("settings").key("lines").key("min"),
    };
    assert_eq!(failure.what(), "lines.min is above lines.max");
}

#[test]
fn language_in_two_sets_names_the_language() {
    let failure = CheckFailure::LanguageInTwoSets {
        rule: "N01".into(),
        language: "java".into(),
        key: KeyPath::root(),
    };
    assert_eq!(failure.what(), "language java is in two language sets");
}
