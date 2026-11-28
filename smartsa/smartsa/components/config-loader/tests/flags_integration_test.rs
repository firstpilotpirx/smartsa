//! The flags layer over real command-line values.

use config_loader::adapters::secondary::flags::args::flags_layer::FlagsLayer;
use config_loader::core::application::config_layer::ConfigLayer;
use config_loader::core::application::flag_entry::FlagEntry;
use config_loader::core::application::load_request::LoadRequest;
use config_loader::core::domain::config_error::ConfigError;
use config_loader::core::domain::origin::Origin;
use config_loader::core::domain::value::Value;

fn flag(flag: &str, key: &str, value: &str) -> FlagEntry {
    FlagEntry {
        flag: flag.to_owned(),
        key: key.to_owned(),
        value: value.to_owned(),
    }
}

fn leaves(request: &LoadRequest) -> Vec<(String, Value, Origin)> {
    FlagsLayer::new()
        .entries(request, &[])
        .unwrap_or_default()
        .into_iter()
        .map(|e| (e.key.to_string(), e.value, e.origin))
        .collect()
}

fn set_flag() -> Origin {
    Origin::Flag("--set".into())
}

#[test]
fn named_flags_come_first_then_each_set_in_order() {
    let request = LoadRequest {
        flags: vec![
            flag("--llm-retries", "settings.llm_retries", "5"),
            flag("--model", "settings.model", "fake-model:2b"),
        ],
        sets: vec![
            "settings.lines.max=80".into(),
            "rules.N01.enabled=false".into(),
        ],
        ..LoadRequest::default()
    };
    assert_eq!(
        leaves(&request),
        [
            (
                "settings.llm_retries".to_owned(),
                Value::Number("5".into()),
                Origin::Flag("--llm-retries".into())
            ),
            (
                "settings.model".to_owned(),
                Value::Str("fake-model:2b".into()),
                Origin::Flag("--model".into())
            ),
            (
                "settings.lines.max".to_owned(),
                Value::Number("80".into()),
                set_flag()
            ),
            (
                "rules.N01.enabled".to_owned(),
                Value::Bool(false),
                set_flag()
            ),
        ]
    );
}

#[test]
fn a_set_value_is_read_as_yaml() {
    let request = LoadRequest {
        sets: vec!["settings.exclude_paths=[\"**/gen/**\", \"**/out/**\"]".into()],
        ..LoadRequest::default()
    };
    assert_eq!(
        leaves(&request),
        [(
            "settings.exclude_paths".to_owned(),
            Value::List(vec![
                Value::Str("**/gen/**".into()),
                Value::Str("**/out/**".into())
            ]),
            set_flag()
        )]
    );
}

#[test]
fn a_set_map_value_is_placed_under_its_path() {
    let request = LoadRequest {
        sets: vec!["settings.lines={min: 1, max: 9}".into()],
        ..LoadRequest::default()
    };
    let keys: Vec<String> = leaves(&request).into_iter().map(|(k, _, _)| k).collect();
    assert_eq!(keys, ["settings.lines.min", "settings.lines.max"]);
}

#[test]
fn a_set_value_may_hold_an_equals_sign() {
    let request = LoadRequest {
        sets: vec!["rules.N01.language_sets[0].name_regex=^a=b$".into()],
        ..LoadRequest::default()
    };
    assert_eq!(
        leaves(&request),
        [(
            "rules.N01.language_sets[0].name_regex".to_owned(),
            Value::Str("^a=b$".into()),
            set_flag()
        )]
    );
}

#[test]
fn a_set_without_an_equals_sign_fails() {
    let request = LoadRequest {
        sets: vec!["settings.parallel".into()],
        ..LoadRequest::default()
    };
    let error = FlagsLayer::new().entries(&request, &[]).unwrap_err();
    assert!(
        matches!(
            error,
            ConfigError::BadValue { .. } | ConfigError::Parse { .. }
        ),
        "{error:?}"
    );
    assert!(
        error.text().contains("settings.parallel"),
        "{}",
        error.text()
    );
}
