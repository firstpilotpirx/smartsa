use super::ConfigError;
use crate::core::domain::origin::Origin;

fn file() -> Origin {
    Origin::File("smartsa.yaml".into())
}

fn strings(items: &[&str]) -> Vec<String> {
    items.iter().map(|s| (*s).to_owned()).collect()
}

#[test]
fn not_found_names_the_file_and_how_to_create_or_name_one() {
    let error = ConfigError::NotFound {
        path: "./smartsa.yaml".into(),
    };
    assert_eq!(error.text(), "no settings file ./smartsa.yaml");
    assert_eq!(
        error.hint(),
        "create smartsa.yaml (see docs/smartsa.example.yaml) or name one with -c"
    );
}

#[test]
fn parse_names_the_layer_and_the_message() {
    let error = ConfigError::Parse {
        origin: file(),
        message: "did not find expected key at line 3".into(),
    };
    assert_eq!(
        error.text(),
        "smartsa.yaml: did not find expected key at line 3"
    );
    assert!(error.hint().contains("YAML"), "{}", error.hint());
}

#[test]
fn unknown_key_from_the_environment_names_the_key_and_the_variable() {
    let error = ConfigError::UnknownKey {
        key: "MODLE".into(),
        origin: Origin::Env("SMARTSA_MODLE".into()),
    };
    assert_eq!(
        error.text(),
        "unknown setting MODLE (from env SMARTSA_MODLE)"
    );
    assert_eq!(
        error.hint(),
        "check the spelling; smartsa --print-config lists every key"
    );
}

#[test]
fn unknown_key_from_the_file_names_the_key_and_the_file() {
    let error = ConfigError::UnknownKey {
        key: "settings.modle".into(),
        origin: file(),
    };
    assert_eq!(
        error.text(),
        "unknown setting settings.modle (from smartsa.yaml)"
    );
}

#[test]
fn missing_key_names_the_key_as_missing() {
    let error = ConfigError::MissingKey {
        key: "rules.N01.severity".into(),
        origin: file(),
    };
    assert_eq!(error.text(), "smartsa.yaml: rules.N01.severity: missing");
    assert!(
        error.hint().contains("rules.N01.severity"),
        "{}",
        error.hint()
    );
}

#[test]
fn bad_value_names_the_value_and_lists_the_allowed_ones() {
    let error = ConfigError::BadValue {
        key: "rules.N01.severity".into(),
        origin: file(),
        value: "fatal".into(),
        allowed: strings(&["error", "warning", "hint"]),
    };
    assert_eq!(
        error.text(),
        "smartsa.yaml: rules.N01.severity: bad value fatal"
    );
    assert_eq!(error.hint(), "use one of: error, warning, hint");
}

#[test]
fn bad_value_with_no_list_asks_for_the_right_type() {
    let error = ConfigError::BadValue {
        key: "settings.parallel".into(),
        origin: Origin::Env("SMARTSA_PARALLEL".into()),
        value: "many".into(),
        allowed: Vec::new(),
    };
    assert_eq!(
        error.text(),
        "env SMARTSA_PARALLEL: settings.parallel: bad value many"
    );
    assert!(
        error.hint().contains("settings.parallel"),
        "{}",
        error.hint()
    );
}

#[test]
fn language_in_two_sets_names_the_rule_and_the_language() {
    let error = ConfigError::LanguageInTwoSets {
        rule: "N01".into(),
        language: "java".into(),
        origin: file(),
    };
    let text = error.text();
    assert!(text.starts_with("smartsa.yaml: rules.N01"), "{text}");
    assert!(text.contains("java"), "{text}");
    assert_ne!(error.hint().len(), 0);
}

#[test]
fn old_rules_form_says_rules_live_in_rule_files() {
    let error = ConfigError::OldRulesForm { origin: file() };
    assert_eq!(
        error.text(),
        "smartsa.yaml: rules: rule bodies no longer live in the settings file"
    );
    assert_eq!(
        error.hint(),
        "move each rule to its own file under a folder in settings.rule_paths; turn rules on with settings.rules"
    );
}

#[test]
fn api_key_in_file_says_to_use_the_environment_variable() {
    let error = ConfigError::ApiKeyInFile {
        key: "settings.llm_api_key".into(),
        origin: file(),
        var: "SMARTSA_LLM_API_KEY".into(),
    };
    assert!(
        error
            .text()
            .starts_with("smartsa.yaml: settings.llm_api_key")
    );
    assert_eq!(
        error.hint(),
        "put the key in the environment variable SMARTSA_LLM_API_KEY (llm_api_key_env)"
    );
}

#[test]
fn unknown_rule_id_lists_the_known_ids() {
    let error = ConfigError::UnknownRuleId {
        id: "X99".into(),
        known: strings(&["N01", "D01"]),
    };
    assert_eq!(error.text(), "unknown rule X99");
    assert_eq!(error.hint(), "use one of: N01, D01");
}

#[test]
fn bad_rule_names_the_key_and_why() {
    let error = ConfigError::BadRule {
        key: "rules.N01.votes".into(),
        origin: file(),
        what: "votes must be 1 or more".into(),
    };
    assert_eq!(
        error.text(),
        "smartsa.yaml: rules.N01.votes: votes must be 1 or more"
    );
    assert!(error.hint().contains("rules.N01.votes"), "{}", error.hint());
}
