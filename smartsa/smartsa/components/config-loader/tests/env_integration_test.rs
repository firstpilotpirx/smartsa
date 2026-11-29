//! The environment layer over a real environment snapshot.

use config_loader::adapters::secondary::env::snapshot::env_layer::EnvLayer;
use config_loader::core::application::config_layer::ConfigLayer;
use config_loader::core::application::entry::Entry;
use config_loader::core::application::load_request::LoadRequest;
use config_loader::core::domain::config_error::ConfigError;
use config_loader::core::domain::key_path::KeyPath;
use config_loader::core::domain::origin::Origin;
use config_loader::core::domain::value::Value;

fn request(vars: &[(&str, &str)]) -> LoadRequest {
    let mut req = LoadRequest::default();
    for (name, value) in vars {
        req.env.insert((*name).to_owned(), (*value).to_owned());
    }
    req
}

fn load(vars: &[(&str, &str)]) -> Result<Vec<Entry>, ConfigError> {
    EnvLayer::new().entries(&request(vars), &[])
}

fn leaves(vars: &[(&str, &str)]) -> Vec<(String, Value, Origin)> {
    load(vars)
        .unwrap_or_default()
        .into_iter()
        .map(|e| (e.key.to_string(), e.value, e.origin))
        .collect()
}

fn env(var: &str) -> Origin {
    Origin::Env(var.to_owned())
}

#[test]
fn a_settings_variable_sets_its_key() {
    assert_eq!(
        leaves(&[("SMARTSA_LLM_URL", "http://gpu-box:8000/v1")]),
        [(
            "settings.llm_url".to_owned(),
            Value::Str("http://gpu-box:8000/v1".into()),
            env("SMARTSA_LLM_URL")
        )]
    );
}

#[test]
fn a_double_underscore_goes_one_level_down() {
    assert_eq!(
        leaves(&[("SMARTSA_LINES__MAX", "80")]),
        [(
            "settings.lines.max".to_owned(),
            Value::Number("80".into()),
            env("SMARTSA_LINES__MAX")
        )]
    );
}

#[test]
fn the_rules_variable_sets_the_rules_setting() {
    assert_eq!(
        leaves(&[("SMARTSA_RULES", "[D01]")]),
        [(
            "settings.rules".to_owned(),
            Value::List(vec![Value::Str("D01".into())]),
            env("SMARTSA_RULES")
        )]
    );
}

#[test]
fn the_stats_variables_set_the_stats_settings() {
    assert_eq!(
        leaves(&[("SMARTSA_STATS", "false")]),
        [(
            "settings.stats".to_owned(),
            Value::Bool(false),
            env("SMARTSA_STATS")
        )]
    );
    assert_eq!(
        leaves(&[("SMARTSA_STATS_DIR", "build/stats")]),
        [(
            "settings.stats_dir".to_owned(),
            Value::Str("build/stats".into()),
            env("SMARTSA_STATS_DIR")
        )]
    );
}

#[test]
fn a_rule_field_is_an_unknown_key() {
    assert_eq!(
        load(&[("SMARTSA_RULES__N01__SEVERITY", "hint")]),
        Err(ConfigError::UnknownKey {
            key: "RULES__N01__SEVERITY".into(),
            origin: env("SMARTSA_RULES__N01__SEVERITY"),
        })
    );
}

#[test]
fn a_value_is_read_as_yaml() {
    let all = leaves(&[("SMARTSA_EXCLUDE_PATHS", "[\"**/gen/**\", \"**/out/**\"]")]);
    assert_eq!(
        all[0].1,
        Value::List(vec![
            Value::Str("**/gen/**".into()),
            Value::Str("**/out/**".into())
        ])
    );
}

#[test]
fn other_variables_are_ignored() {
    assert_eq!(leaves(&[("PATH", "/bin"), ("HOME", "/home/someone")]), []);
}

#[test]
fn the_config_and_key_variables_are_skipped() {
    let all = leaves(&[
        ("SMARTSA_CONFIG", "other.yaml"),
        ("SMARTSA_LLM_API_KEY", "fake-key-123"),
        ("SMARTSA_MODEL", "fake-model:2b"),
    ]);
    let keys: Vec<&str> = all.iter().map(|(k, _, _)| k.as_str()).collect();
    assert_eq!(keys, ["settings.model"]);
}

#[test]
fn the_variable_the_settings_name_for_the_key_is_skipped() {
    let below = [Entry {
        key: KeyPath::parse("settings.llm_api_key_env").unwrap(),
        value: Value::Str("SMARTSA_TOKEN".into()),
        origin: Origin::File("smartsa.yaml".into()),
    }];
    let entries = EnvLayer::new()
        .entries(&request(&[("SMARTSA_TOKEN", "fake-key-123")]), &below)
        .unwrap();
    assert_eq!(entries, []);
}

#[test]
fn the_key_variable_name_has_no_variable_of_its_own() {
    let error = load(&[("SMARTSA_LLM_API_KEY_ENV", "OTHER")]).unwrap_err();
    assert!(matches!(error, ConfigError::UnknownKey { .. }), "{error:?}");
}

#[test]
fn a_set_no_color_turns_colour_off() {
    assert_eq!(
        leaves(&[("NO_COLOR", "1")]),
        [(
            "settings.color".to_owned(),
            Value::Str("never".into()),
            env("NO_COLOR")
        )]
    );
}

#[test]
fn an_empty_no_color_does_nothing() {
    assert_eq!(leaves(&[("NO_COLOR", "")]), []);
}

#[test]
fn the_colour_variable_beats_no_color() {
    assert_eq!(
        leaves(&[("NO_COLOR", "1"), ("SMARTSA_COLOR", "always")]),
        [(
            "settings.color".to_owned(),
            Value::Str("always".into()),
            env("SMARTSA_COLOR")
        )]
    );
}

#[test]
fn an_unknown_key_fails_naming_it_and_the_variable() {
    let error = load(&[("SMARTSA_MODLE", "x")]).unwrap_err();
    assert_eq!(
        error,
        ConfigError::UnknownKey {
            key: "MODLE".into(),
            origin: env("SMARTSA_MODLE"),
        }
    );
}
