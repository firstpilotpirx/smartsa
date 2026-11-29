use std::sync::{Arc, Mutex};

use super::ConfigLoader;
use crate::core::application::config_decoder::MockConfigDecoder;
use crate::core::application::config_layer::{ConfigLayer, MockConfigLayer};
use crate::core::application::decode_error::DecodeError;
use crate::core::application::entry::Entry;
use crate::core::application::load_config::LoadConfig;
use crate::core::application::load_request::LoadRequest;
use crate::core::application::rule_file::RuleFile;
use crate::core::application::rule_files::{MockRuleFiles, RuleFiles};
use crate::core::domain::config::Config;
use crate::core::domain::config_error::ConfigError;
use crate::core::domain::key_path::KeyPath;
use crate::core::domain::origin::Origin;
use crate::core::domain::test_fixtures::{config, language_set, rule};
use crate::core::domain::value::Value;

fn path(text: &str) -> KeyPath {
    KeyPath::parse(text).unwrap()
}

fn entry(key: &str, value: Value, origin: &Origin) -> Entry {
    Entry {
        key: path(key),
        value,
        origin: origin.clone(),
    }
}

fn num(text: &str) -> Value {
    Value::Number(text.to_owned())
}

fn s(text: &str) -> Value {
    Value::Str(text.to_owned())
}

fn file() -> Origin {
    Origin::File("smartsa.yaml".into())
}

fn built_in(id: &str) -> Origin {
    Origin::BuiltInRule(format!("{id}.yaml"))
}

fn layer(entries: Vec<Entry>) -> Box<dyn ConfigLayer> {
    let mut mock = MockConfigLayer::new();
    mock.expect_entries()
        .returning(move |_, _| Ok(entries.clone()));
    Box::new(mock)
}

/// The settings of `config()` with no rule: the decoder leaves rules empty.
fn settings_only() -> Config {
    Config {
        rules: Vec::new(),
        ..config()
    }
}

/// A decoder that gives `settings_only()` and decodes a rule tree as the
/// fixture rule of its id.
fn decoder_ok() -> MockConfigDecoder {
    let mut decoder = MockConfigDecoder::new();
    decoder.expect_decode().returning(|_| Ok(settings_only()));
    decoder.expect_decode_rule().returning(|key, _| {
        Ok(rule(key.segments().last().map_or("", String::as_str)))
    });
    decoder
}

fn decoder_err(error: DecodeError) -> MockConfigDecoder {
    let mut decoder = MockConfigDecoder::new();
    decoder
        .expect_decode()
        .returning(move |_| Err(error.clone()));
    decoder
}

fn rule_tree(id: &str) -> Value {
    Value::Map(vec![
        ("id".into(), s(id)),
        ("name".into(), s(&format!("Rule {id}"))),
    ])
}

/// Built-in rule files N01 and D01.
fn rule_files() -> Vec<Box<dyn RuleFiles>> {
    let mut mock = MockRuleFiles::new();
    mock.expect_files().returning(|_, _| {
        Ok(["N01", "D01"]
            .iter()
            .map(|id| RuleFile {
                origin: built_in(id),
                tree: rule_tree(id),
            })
            .collect())
    });
    vec![Box::new(mock)]
}

fn defaults_and_file() -> Vec<Box<dyn ConfigLayer>> {
    vec![
        layer(vec![
            entry("settings.parallel", num("1"), &Origin::Default),
            entry("settings.base", s("main"), &Origin::Default),
        ]),
        layer(vec![entry("settings.parallel", num("4"), &file())]),
    ]
}

fn loader(layers: Vec<Box<dyn ConfigLayer>>, decoder: MockConfigDecoder) -> ConfigLoader {
    ConfigLoader::new(layers, Box::new(decoder), rule_files())
}

#[test]
fn a_later_layer_replaces_a_value_key_by_key_in_place() {
    let merged = loader(defaults_and_file(), decoder_ok())
        .load(&LoadRequest::default())
        .unwrap();
    let keys: Vec<String> = merged.entries.iter().map(|e| e.key.to_string()).collect();
    assert_eq!(
        keys,
        [
            "settings.parallel",
            "settings.base",
            "rules.N01.name",
            "rules.D01.name"
        ]
    );
    assert_eq!(merged.entries[0].value, num("4"));
    assert_eq!(merged.entries[0].origin, file());
    assert_eq!(merged.entries[1].origin, Origin::Default);
}

#[test]
fn the_decoder_gets_the_merged_tree() {
    let seen: Arc<Mutex<Option<Value>>> = Arc::new(Mutex::new(None));
    let captured = Arc::clone(&seen);
    let mut decoder = decoder_ok();
    decoder.checkpoint();
    decoder.expect_decode().returning(move |tree| {
        *captured.lock().unwrap() = Some(tree.clone());
        Ok(settings_only())
    });
    decoder
        .expect_decode_rule()
        .returning(|key, _| Ok(rule(key.segments().last().map_or("", String::as_str))));
    loader(defaults_and_file(), decoder)
        .load(&LoadRequest::default())
        .unwrap();
    let tree = seen.lock().unwrap().clone().unwrap();
    assert!(tree.flatten().contains(&(path("settings.parallel"), num("4"))));
}

#[test]
fn each_layer_sees_what_the_lower_layers_gave() {
    let mut upper = MockConfigLayer::new();
    upper
        .expect_entries()
        .withf(|_, below| below.iter().any(|e| e.key.to_string() == "settings.base"))
        .returning(|_, _| Ok(Vec::new()));
    let layers: Vec<Box<dyn ConfigLayer>> = vec![
        layer(vec![entry("settings.base", s("main"), &Origin::Default)]),
        Box::new(upper),
    ];
    assert!(
        loader(layers, decoder_ok())
            .load(&LoadRequest::default())
            .is_ok()
    );
}

#[test]
fn a_layer_error_stops_the_load() {
    let mut failing = MockConfigLayer::new();
    failing.expect_entries().returning(|_, _| {
        Err(ConfigError::UnknownKey {
            key: "MODLE".into(),
            origin: Origin::Env("SMARTSA_MODLE".into()),
        })
    });
    let error = loader(vec![Box::new(failing)], decoder_ok())
        .load(&LoadRequest::default())
        .unwrap_err();
    assert_eq!(
        error.text(),
        "unknown setting MODLE (from env SMARTSA_MODLE)"
    );
}

#[test]
fn rules_in_the_settings_file_are_the_old_form() {
    let layers = vec![layer(vec![entry("rules[0].id", s("N01"), &file())])];
    let error = loader(layers, decoder_ok())
        .load(&LoadRequest::default())
        .unwrap_err();
    assert_eq!(error, ConfigError::OldRulesForm { origin: file() });
}

#[test]
fn a_rule_field_from_another_layer_is_an_unknown_key() {
    let set = Origin::Flag("--set".into());
    let layers = vec![layer(vec![entry("rules.N01.severity", s("hint"), &set)])];
    let error = loader(layers, decoder_ok())
        .load(&LoadRequest::default())
        .unwrap_err();
    assert_eq!(
        error,
        ConfigError::UnknownKey {
            key: "rules.N01.severity".into(),
            origin: set,
        }
    );
}

#[test]
fn a_bad_value_is_mapped_to_the_layer_of_its_key() {
    let decoder = decoder_err(DecodeError::BadValue {
        key: path("settings.parallel"),
        value: "many".into(),
        allowed: Vec::new(),
    });
    let error = loader(defaults_and_file(), decoder)
        .load(&LoadRequest::default())
        .unwrap_err();
    assert_eq!(
        error,
        ConfigError::BadValue {
            key: "settings.parallel".into(),
            origin: file(),
            value: "many".into(),
            allowed: Vec::new(),
        }
    );
}

#[test]
fn a_missing_key_takes_the_layer_of_its_nearest_parent() {
    let decoder = decoder_err(DecodeError::Missing {
        key: path("settings.lines.min"),
    });
    let layers = vec![layer(vec![entry("settings.lines.max", num("80"), &file())])];
    let error = loader(layers, decoder)
        .load(&LoadRequest::default())
        .unwrap_err();
    assert_eq!(
        error,
        ConfigError::MissingKey {
            key: "settings.lines.min".into(),
            origin: file(),
        }
    );
}

#[test]
fn an_unknown_key_is_mapped_to_its_layer() {
    let layers = vec![layer(vec![entry("settings.modle", s("x"), &file())])];
    let decoder = decoder_err(DecodeError::Unknown {
        key: path("settings.modle"),
    });
    let error = loader(layers, decoder)
        .load(&LoadRequest::default())
        .unwrap_err();
    assert_eq!(
        error,
        ConfigError::UnknownKey {
            key: "settings.modle".into(),
            origin: file(),
        }
    );
}

#[test]
fn a_rule_decode_error_names_the_rule_file() {
    let mut decoder = MockConfigDecoder::new();
    decoder.expect_decode().returning(|_| Ok(settings_only()));
    decoder.expect_decode_rule().returning(|key, _| {
        Err(DecodeError::BadValue {
            key: key.key("severity"),
            value: "fatal".into(),
            allowed: vec!["error".into(), "warning".into(), "hint".into()],
        })
    });
    let error = loader(defaults_and_file(), decoder)
        .load(&LoadRequest::default())
        .unwrap_err();
    assert_eq!(
        error,
        ConfigError::BadValue {
            key: "rules.N01.severity".into(),
            origin: built_in("N01"),
            value: "fatal".into(),
            allowed: vec!["error".into(), "warning".into(), "hint".into()],
        }
    );
}

#[test]
fn a_failed_rule_check_names_the_rule_file() {
    let mut decoder = MockConfigDecoder::new();
    decoder.expect_decode().returning(|_| Ok(settings_only()));
    decoder.expect_decode_rule().returning(|key, _| {
        let mut checked = rule(key.segments().last().map_or("", String::as_str));
        checked.language_sets = vec![language_set(&["java"]), language_set(&["java"])];
        Ok(checked)
    });
    let error = loader(defaults_and_file(), decoder)
        .load(&LoadRequest::default())
        .unwrap_err();
    assert_eq!(
        error,
        ConfigError::LanguageInTwoSets {
            rule: "N01".into(),
            language: "java".into(),
            origin: built_in("N01"),
        }
    );
}

#[test]
fn only_the_rules_the_settings_name_are_on() {
    let mut decoder = decoder_ok();
    decoder.checkpoint();
    decoder.expect_decode().returning(|_| {
        let mut one = settings_only();
        one.settings.rules = vec!["D01".into()];
        Ok(one)
    });
    decoder
        .expect_decode_rule()
        .returning(|key, _| Ok(rule(key.segments().last().map_or("", String::as_str))));
    let merged = loader(defaults_and_file(), decoder)
        .load(&LoadRequest::default())
        .unwrap();
    assert_eq!(merged.config.rule_ids(), ["D01"]);
    assert!(merged.entries.iter().all(|e| !e.key.to_string().starts_with("rules.N01")));
    assert_eq!(
        merged.origin_of(&path("rules.D01.name")),
        Some(&built_in("D01"))
    );
}

#[test]
fn an_unknown_rules_entry_lists_the_available_ids() {
    let mut decoder = decoder_ok();
    decoder.checkpoint();
    decoder.expect_decode().returning(|_| {
        let mut one = settings_only();
        one.settings.rules = vec!["X99".into()];
        Ok(one)
    });
    decoder
        .expect_decode_rule()
        .returning(|key, _| Ok(rule(key.segments().last().map_or("", String::as_str))));
    let error = loader(defaults_and_file(), decoder)
        .load(&LoadRequest::default())
        .unwrap_err();
    assert_eq!(
        error,
        ConfigError::UnknownRuleId {
            id: "X99".into(),
            origin: Origin::Default,
            known: vec!["N01".into(), "D01".into()],
        }
    );
}

#[test]
fn a_rule_file_with_no_id_fails() {
    let mut files = MockRuleFiles::new();
    files.expect_files().returning(|_, _| {
        Ok(vec![RuleFile {
            origin: built_in("N01"),
            tree: Value::Map(vec![("name".into(), s("a"))]),
        }])
    });
    let error = ConfigLoader::new(defaults_and_file(), Box::new(decoder_ok()), vec![Box::new(files)])
        .load(&LoadRequest::default())
        .unwrap_err();
    assert_eq!(
        error,
        ConfigError::MissingKey {
            key: "id".into(),
            origin: built_in("N01"),
        }
    );
}

#[test]
fn an_unknown_rule_id_lists_the_known_ids() {
    let request = LoadRequest {
        only_rules: vec!["X99".into()],
        ..LoadRequest::default()
    };
    let error = loader(defaults_and_file(), decoder_ok())
        .load(&request)
        .unwrap_err();
    assert_eq!(
        error,
        ConfigError::UnknownRuleId {
            id: "X99".into(),
            origin: Origin::Flag("--rule".into()),
            known: vec!["N01".into(), "D01".into()],
        }
    );
}

#[test]
fn an_unknown_skip_rule_id_fails_too() {
    let request = LoadRequest {
        skip_rules: vec!["N01".into(), "Z00".into()],
        ..LoadRequest::default()
    };
    let error = loader(defaults_and_file(), decoder_ok())
        .load(&request)
        .unwrap_err();
    assert!(matches!(
        error,
        ConfigError::UnknownRuleId { ref id, ref origin, .. }
            if id == "Z00" && *origin == Origin::Flag("--skip-rule".into())
    ));
}

#[test]
fn the_api_key_is_read_from_the_variable_the_settings_name() {
    let mut request = LoadRequest::default();
    request
        .env
        .insert("SMARTSA_LLM_API_KEY".into(), "fake-key-123".into());
    let merged = loader(defaults_and_file(), decoder_ok())
        .load(&request)
        .unwrap();
    assert_eq!(merged.api_key_var, "SMARTSA_LLM_API_KEY");
    assert_eq!(
        merged.api_key.map(|k| k.expose().to_owned()),
        Some("fake-key-123".into())
    );
}

#[test]
fn no_variable_means_no_api_key() {
    let merged = loader(defaults_and_file(), decoder_ok())
        .load(&LoadRequest::default())
        .unwrap();
    assert_eq!(merged.api_key, None);
    assert_eq!(merged.api_key_var, "SMARTSA_LLM_API_KEY");
}
