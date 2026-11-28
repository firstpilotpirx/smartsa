use super::PatternError;

fn error() -> PatternError {
    PatternError {
        rule: "N01".into(),
        key: "rules.N01.language_sets[0].name_regex".into(),
        detail: "unclosed group".into(),
    }
}

#[test]
fn the_text_names_the_rule_the_key_and_the_reason() {
    assert_eq!(
        error().text(),
        "rule N01 has a pattern that does not compile at rules.N01.language_sets[0].name_regex: unclosed group"
    );
}

#[test]
fn the_hint_names_the_key() {
    assert!(
        error()
            .hint()
            .starts_with("fix rules.N01.language_sets[0].name_regex in the settings file")
    );
}
