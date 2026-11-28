use crate::core::domain::check_failure::CheckFailure;
use crate::core::domain::line_limit::LineLimit;
use crate::core::domain::test_fixtures::{config, language_set};

#[test]
fn the_sample_config_passes() {
    assert_eq!(config().check(), Ok(()));
}

#[test]
fn settings_lines_with_min_above_max_fail() {
    let mut checked = config();
    checked.settings.lines = LineLimit { min: 200, max: 120 };
    let failure = checked.check().unwrap_err();
    assert!(matches!(failure, CheckFailure::LinesMinAboveMax { .. }));
    assert_eq!(failure.key().to_string(), "settings.lines.min");
}

#[test]
fn a_bad_rule_fails_the_config() {
    let mut checked = config();
    checked.rules[1].language_sets = vec![language_set(&["go"]), language_set(&["go"])];
    let failure = checked.check().unwrap_err();
    assert_eq!(
        failure.key().to_string(),
        "rules.D01.language_sets[1].languages"
    );
}

#[test]
fn rule_ids_are_in_file_order() {
    assert_eq!(config().rule_ids(), ["N01", "D01"]);
}
