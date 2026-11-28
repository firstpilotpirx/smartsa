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
        ]
    );
}

#[test]
fn the_values_are_those_of_the_design() {
    let values: Vec<Value> = leaves().unwrap().into_iter().map(|(_, v, _)| v).collect();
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
        ]
    );
}

#[test]
fn every_value_comes_from_the_default() {
    let all = leaves().unwrap();
    assert_ne!(all.len(), 0, "the defaults layer gave no values");
    assert!(all.iter().all(|(_, _, o)| *o == Origin::Default));
}
