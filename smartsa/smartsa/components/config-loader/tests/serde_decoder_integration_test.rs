//! The serde decoder over trees read from real YAML text.

use config_loader::adapters::secondary::decoder::serde::serde_decoder::SerdeDecoder;
use config_loader::adapters::secondary::yaml_value::yaml_serde::yaml_value::parse_yaml;
use config_loader::core::application::config_decoder::ConfigDecoder;
use config_loader::core::application::decode_error::DecodeError;
use config_loader::core::domain::config::Config;
use config_loader::core::domain::fail_on::FailOn;
use config_loader::core::domain::key_path::KeyPath;
use config_loader::core::domain::rule::Rule;
use config_loader::core::domain::value::Value;

const VALID: &str = include_str!("fixtures/valid.smartsa.yaml");
const RULE_P01: &str = include_str!("fixtures/rules/P01.yaml");
const EXAMPLE: &str = include_str!("../../../../../docs/smartsa.example.yaml");

/// The settings the fixture leaves to the defaults layer: the decoder sees a merged tree.
const DEFAULTED_SETTINGS: &str = "settings:
  llm_url: http://localhost:11434/v1
  llm_api_key_env: SMARTSA_LLM_API_KEY
  llm_timeout_seconds: 60
  llm_retries: 2
  base: main
  fail_on: error
  color: auto
  cache: true
  cache_dir: .smartsa/cache
  stats: true
  stats_dir: .smartsa/stats
  rule_paths: []
  rules: []
";

/// The prompt template the defaults layer gives when the file has none.
const DEFAULTED_TEMPLATE: &str = "prompt_template: \"RULE: {name}\\n\"\n";
/// The change prompt template the defaults layer gives when the file has none.
const DEFAULTED_CHANGE_TEMPLATE: &str = "change_prompt_template: \"BEFORE: {before}\\n\"\n";
/// The pair prompt template the defaults layer gives when the file has none.
const DEFAULTED_PAIR_TEMPLATE: &str = "pair_prompt_template: \"PAIR: {name}\\n\"\n";

/// Reads the text the way the loader hands it on: flattened and rebuilt.
/// The outer error is a fixture that does not read; the inner one is the decoder's answer.
fn decode(text: &str) -> Result<Result<Config, DecodeError>, String> {
    let mut merged = if text.contains("llm_url:") {
        text.to_owned()
    } else {
        text.replacen("settings:\n", DEFAULTED_SETTINGS, 1)
    };
    if !merged
        .lines()
        .any(|line| line.starts_with("prompt_template:"))
    {
        merged.push_str(DEFAULTED_TEMPLATE);
    }
    if !merged.contains("change_prompt_template:") {
        merged.push_str(DEFAULTED_CHANGE_TEMPLATE);
    }
    if !merged.contains("pair_prompt_template:") {
        merged.push_str(DEFAULTED_PAIR_TEMPLATE);
    }
    let tree = parse_yaml(&merged)?;
    Ok(SerdeDecoder::new().decode(&Value::unflatten(&tree.flatten())))
}

fn decode_rule(text: &str) -> Result<Result<Rule, DecodeError>, String> {
    let tree = parse_yaml(text)?;
    let key = KeyPath::parse("rules.P01").ok_or("a key path")?;
    Ok(SerdeDecoder::new().decode_rule(&key, &tree))
}

#[test]
fn a_rule_file_decodes() {
    let rule = decode_rule(RULE_P01).unwrap().unwrap();
    assert_eq!(rule.id, "P01");
    assert!(!rule.needs_message);
    assert_eq!(rule.language_sets[0].languages, ["java", "typescript"]);
}

#[test]
fn a_bad_rule_value_is_placed_under_the_rule_key() {
    let text = RULE_P01.replacen("severity: error", "severity: fatal", 1);
    let error = decode_rule(&text).unwrap().unwrap_err();
    assert_eq!(error.key().to_string(), "rules.P01.severity");
}

#[test]
fn a_missing_rule_field_is_placed_under_the_rule_key() {
    let text = RULE_P01.replacen("severity: error\n", "", 1);
    let error = decode_rule(&text).unwrap().unwrap_err();
    assert!(matches!(error, DecodeError::Missing { .. }), "{error:?}");
    assert_eq!(error.key().to_string(), "rules.P01.severity");
}

#[test]
fn an_enabled_field_is_unknown() {
    let text = RULE_P01.replacen("severity: error\n", "severity: error\nenabled: true\n", 1);
    let error = decode_rule(&text).unwrap().unwrap_err();
    assert!(matches!(error, DecodeError::Unknown { .. }), "{error:?}");
    assert_eq!(error.key().to_string(), "rules.P01.enabled");
}

#[test]
fn the_valid_fixture_decodes() {
    let config = decode(VALID).unwrap().unwrap();
    assert_eq!(config.settings.model, "fake-model:1b");
    assert_eq!(config.settings.fail_on, FailOn::Error);
    assert_eq!(config.settings.lines.max, 120);
    assert_eq!(config.rules.len(), 0);
}

#[test]
fn the_example_file_decodes() {
    let config = decode(EXAMPLE).unwrap().unwrap();
    assert_eq!(config.settings.model, "qwen3-30b-a3b-thinking-2507-mlx");
    assert_eq!(config.settings.llm_url, "http://127.0.0.1:1234/v1");
    assert_eq!(config.settings.llm_timeout_seconds, 180);
    assert_eq!(config.settings.temperature, "0");
}

#[test]
fn an_unknown_settings_key_fails_with_its_path() {
    let text = VALID.replace(
        "  model: fake-model:1b\n",
        "  model: fake-model:1b\n  modle: x\n",
    );
    let error = decode(&text).unwrap().unwrap_err();
    assert!(matches!(error, DecodeError::Unknown { .. }), "{error:?}");
    assert_eq!(error.key().to_string(), "settings.modle");
}

#[test]
fn a_missing_settings_key_fails_with_its_path() {
    let text = VALID.replace("  model: fake-model:1b\n", "");
    let error = decode(&text).unwrap().unwrap_err();
    assert_eq!(
        error,
        DecodeError::Missing {
            key: config_loader::core::domain::key_path::KeyPath::parse("settings.model").unwrap()
        }
    );
}

#[test]
fn a_bad_value_names_the_value_and_the_allowed_ones() {
    let settings = DEFAULTED_SETTINGS.replacen("fail_on: error", "fail_on: fatal", 1);
    let text = VALID.replacen("settings:\n", &settings, 1);
    let error = decode(&text).unwrap().unwrap_err();
    match error {
        DecodeError::BadValue {
            key,
            value,
            allowed,
        } => {
            assert_eq!(key.to_string(), "settings.fail_on");
            assert_eq!(value, "fatal");
            assert_eq!(allowed, ["error", "warning", "hint", "never"]);
        }
        other => panic!("expected BadValue, got {other:?}"),
    }
}

#[test]
fn a_value_of_the_wrong_type_fails_with_its_path() {
    let text = VALID.replace("  parallel: 1\n", "  parallel: many\n");
    let error = decode(&text).unwrap().unwrap_err();
    assert!(matches!(error, DecodeError::BadValue { .. }), "{error:?}");
    assert_eq!(error.key().to_string(), "settings.parallel");
}
