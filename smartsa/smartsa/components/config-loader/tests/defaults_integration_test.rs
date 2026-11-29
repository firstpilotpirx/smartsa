//! The built-in defaults layer.

use config_loader::adapters::secondary::defaults::built_in::defaults_layer::DefaultsLayer;
use config_loader::core::application::config_layer::ConfigLayer;
use config_loader::core::application::load_request::LoadRequest;
use config_loader::core::domain::config_error::ConfigError;
use config_loader::core::domain::origin::Origin;
use config_loader::core::domain::value::Value;

fn leaves() -> Result<Vec<(String, Value, Origin)>, ConfigError> {
    let entries = DefaultsLayer::new().entries(&LoadRequest::default(), &[])?;
    Ok(entries
        .into_iter()
        .map(|e| (e.key.to_string(), e.value, e.origin))
        .collect())
}

fn s(text: &str) -> Value {
    Value::Str(text.to_owned())
}

fn n(text: &str) -> Value {
    Value::Number(text.to_owned())
}

#[test]
fn every_settings_key_but_model_has_a_default_in_the_example_order() {
    let keys: Vec<String> = leaves().unwrap().into_iter().map(|(k, _, _)| k).collect();
    assert_eq!(
        keys,
        [
            "settings.temperature",
            "settings.exclude_paths",
            "settings.lines.min",
            "settings.lines.max",
            "settings.only_changed_lines",
            "settings.llm_url",
            "settings.llm_api_key_env",
            "settings.llm_timeout_seconds",
            "settings.llm_retries",
            "settings.parallel",
            "settings.base",
            "settings.fail_on",
            "settings.color",
            "settings.cache",
            "settings.cache_dir",
            "settings.stats",
            "settings.stats_dir",
            "settings.rule_paths",
            "settings.rules",
            "prompt_template",
            "change_prompt_template",
            "pair_prompt_template",
        ]
    );
}

fn template_of(key: &str) -> Option<Value> {
    leaves()
        .ok()?
        .into_iter()
        .find(|(k, _, _)| k == key)
        .map(|(_, value, _)| value)
}

#[test]
fn the_prompt_template_is_the_built_in_text() {
    assert_eq!(
        template_of("prompt_template"),
        Some(s(include_str!("../rules/prompt_template.txt")))
    );
}

#[test]
fn the_pair_prompt_template_is_the_built_in_text() {
    assert_eq!(
        template_of("pair_prompt_template"),
        Some(s(include_str!("../rules/pair_prompt_template.txt")))
    );
}

#[test]
fn the_change_prompt_template_is_the_built_in_text() {
    assert_eq!(
        template_of("change_prompt_template"),
        Some(s(include_str!("../rules/change_prompt_template.txt")))
    );
}

#[test]
fn a_settings_path_is_a_key_or_a_map_of_keys() {
    assert!(DefaultsLayer::is_settings_path("model"));
    assert!(DefaultsLayer::is_settings_path("lines"));
    assert!(DefaultsLayer::is_settings_path("lines.max"));
    assert!(DefaultsLayer::is_settings_path("rules"));
    assert!(!DefaultsLayer::is_settings_path("rules.n01.severity"));
    assert!(!DefaultsLayer::is_settings_path("line"));
    assert!(!DefaultsLayer::is_settings_path("modle"));
}

#[test]
fn the_values_are_those_of_the_design() {
    let mut values: Vec<Value> = leaves().unwrap().into_iter().map(|(_, v, _)| v).collect();
    values.truncate(values.len() - 3);
    assert_eq!(
        values,
        [
            n("0"),
            Value::List(vec![]),
            n("3"),
            n("120"),
            Value::Bool(false),
            s("http://localhost:11434/v1"),
            s("SMARTSA_LLM_API_KEY"),
            n("60"),
            n("2"),
            n("1"),
            s("main"),
            s("error"),
            s("auto"),
            Value::Bool(true),
            s(".smartsa/cache"),
            Value::Bool(true),
            s(".smartsa/stats"),
            Value::List(vec![]),
            Value::List(vec![]),
        ]
    );
}

#[test]
fn every_value_comes_from_the_default() {
    let all = leaves().unwrap();
    assert_ne!(all.len(), 0, "the defaults layer gave no values");
    assert!(all.iter().all(|(_, _, o)| *o == Origin::Default));
}
