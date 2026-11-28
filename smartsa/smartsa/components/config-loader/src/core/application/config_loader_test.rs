use std::sync::{Arc, Mutex};

use super::ConfigLoader;
use crate::core::application::config_decoder::MockConfigDecoder;
use crate::core::application::config_layer::{ConfigLayer, MockConfigLayer};
use crate::core::application::decode_error::DecodeError;
use crate::core::application::entry::Entry;
use crate::core::application::load_config::LoadConfig;
use crate::core::application::load_request::LoadRequest;
use crate::core::domain::config_error::ConfigError;
use crate::core::domain::key_path::KeyPath;
use crate::core::domain::origin::Origin;
use crate::core::domain::test_fixtures::{config, language_set};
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

fn file() -> Origin {
    Origin::File("smartsa.yaml".into())
}

fn layer(entries: Vec<Entry>) -> Box<dyn ConfigLayer> {
    let mut mock = MockConfigLayer::new();
    mock.expect_entries()
        .returning(move |_, _| Ok(entries.clone()));
    Box::new(mock)
}

fn decoder_ok() -> MockConfigDecoder {
    let mut decoder = MockConfigDecoder::new();
    decoder.expect_decode().returning(|_| Ok(config()));
    decoder
}

fn decoder_err(error: DecodeError) -> MockConfigDecoder {
    let mut decoder = MockConfigDecoder::new();
    decoder
        .expect_decode()
        .returning(move |_| Err(error.clone()));
    decoder
}

fn defaults_and_file() -> Vec<Box<dyn ConfigLayer>> {
    vec![
        layer(vec![
            entry("settings.parallel", num("1"), &Origin::Default),
            entry("settings.base", Value::Str("main".into()), &Origin::Default),
        ]),
        layer(vec![
            entry("settings.parallel", num("4"), &file()),
            entry("rules.N01.name", Value::Str("a".into()), &file()),
            entry("rules.N01.severity", Value::Str("fatal".into()), &file()),
        ]),
    ]
}

#[test]
fn a_later_layer_replaces_a_value_key_by_key_in_place() {
    let loader = ConfigLoader::new(defaults_and_file(), Box::new(decoder_ok()));
    let merged = loader.load(&LoadRequest::default()).unwrap();
    let keys: Vec<String> = merged.entries.iter().map(|e| e.key.to_string()).collect();
    assert_eq!(
        keys,
        [
            "settings.parallel",
            "settings.base",
            "rules.N01.name",
            "rules.N01.severity"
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
    let mut decoder = MockConfigDecoder::new();
    decoder.expect_decode().returning(move |tree| {
        *captured.lock().unwrap() = Some(tree.clone());
        Ok(config())
    });
    let loader = ConfigLoader::new(defaults_and_file(), Box::new(decoder));
    loader.load(&LoadRequest::default()).unwrap();
    let tree = seen.lock().unwrap().clone().unwrap();
    let leaves = tree.flatten(&file()).unwrap();
    assert!(leaves.contains(&(path("settings.parallel"), num("4"))));
}

#[test]
fn each_layer_sees_what_the_lower_layers_gave() {
    let mut upper = MockConfigLayer::new();
    upper
        .expect_entries()
        .withf(|_, below| below.iter().any(|e| e.key.to_string() == "settings.base"))
        .returning(|_, _| Ok(Vec::new()));
    let layers: Vec<Box<dyn ConfigLayer>> = vec![
        layer(vec![entry(
            "settings.base",
            Value::Str("main".into()),
            &Origin::Default,
        )]),
        Box::new(upper),
    ];
    let loader = ConfigLoader::new(layers, Box::new(decoder_ok()));
    assert!(loader.load(&LoadRequest::default()).is_ok());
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
    let loader = ConfigLoader::new(vec![Box::new(failing)], Box::new(decoder_ok()));
    let error = loader.load(&LoadRequest::default()).unwrap_err();
    assert_eq!(
        error.text(),
        "unknown setting MODLE (from env SMARTSA_MODLE)"
    );
}

#[test]
fn a_bad_value_is_mapped_to_the_layer_of_its_key() {
    let decoder = decoder_err(DecodeError::BadValue {
        key: path("rules.N01.severity"),
        value: "fatal".into(),
        allowed: vec!["error".into(), "warning".into(), "hint".into()],
    });
    let loader = ConfigLoader::new(defaults_and_file(), Box::new(decoder));
    let error = loader.load(&LoadRequest::default()).unwrap_err();
    assert_eq!(
        error,
        ConfigError::BadValue {
            key: "rules.N01.severity".into(),
            origin: file(),
            value: "fatal".into(),
            allowed: vec!["error".into(), "warning".into(), "hint".into()],
        }
    );
}

#[test]
fn a_missing_key_takes_the_layer_of_its_nearest_parent() {
    let decoder = decoder_err(DecodeError::Missing {
        key: path("rules.N01.scope"),
    });
    let loader = ConfigLoader::new(defaults_and_file(), Box::new(decoder));
    let error = loader.load(&LoadRequest::default()).unwrap_err();
    assert_eq!(
        error,
        ConfigError::MissingKey {
            key: "rules.N01.scope".into(),
            origin: file(),
        }
    );
}

#[test]
fn an_unknown_key_is_mapped_to_its_layer() {
    let layers = vec![layer(vec![entry(
        "settings.modle",
        Value::Str("x".into()),
        &file(),
    )])];
    let decoder = decoder_err(DecodeError::Unknown {
        key: path("settings.modle"),
    });
    let loader = ConfigLoader::new(layers, Box::new(decoder));
    let error = loader.load(&LoadRequest::default()).unwrap_err();
    assert_eq!(
        error,
        ConfigError::UnknownKey {
            key: "settings.modle".into(),
            origin: file(),
        }
    );
}

#[test]
fn a_failed_domain_check_is_mapped_to_the_layer_of_its_key() {
    let mut checked = config();
    checked.rules[0].language_sets = vec![language_set(&["java"]), language_set(&["java"])];
    let mut decoder = MockConfigDecoder::new();
    decoder
        .expect_decode()
        .returning(move |_| Ok(checked.clone()));
    let layers = vec![layer(vec![entry(
        "rules.N01.language_sets[1].languages",
        Value::List(vec![Value::Str("java".into())]),
        &file(),
    )])];
    let loader = ConfigLoader::new(layers, Box::new(decoder));
    let error = loader.load(&LoadRequest::default()).unwrap_err();
    assert_eq!(
        error,
        ConfigError::LanguageInTwoSets {
            rule: "N01".into(),
            language: "java".into(),
            origin: file(),
        }
    );
}

#[test]
fn an_unknown_rule_id_lists_the_known_ids() {
    let loader = ConfigLoader::new(defaults_and_file(), Box::new(decoder_ok()));
    let request = LoadRequest {
        only_rules: vec!["X99".into()],
        ..LoadRequest::default()
    };
    let error = loader.load(&request).unwrap_err();
    assert_eq!(
        error,
        ConfigError::UnknownRuleId {
            id: "X99".into(),
            known: vec!["N01".into(), "D01".into()],
        }
    );
}

#[test]
fn an_unknown_skip_rule_id_fails_too() {
    let loader = ConfigLoader::new(defaults_and_file(), Box::new(decoder_ok()));
    let request = LoadRequest {
        skip_rules: vec!["N01".into(), "Z00".into()],
        ..LoadRequest::default()
    };
    let error = loader.load(&request).unwrap_err();
    assert!(matches!(error, ConfigError::UnknownRuleId { ref id, .. } if id == "Z00"));
}

#[test]
fn the_api_key_is_read_from_the_variable_the_settings_name() {
    let loader = ConfigLoader::new(defaults_and_file(), Box::new(decoder_ok()));
    let mut request = LoadRequest::default();
    request
        .env
        .insert("SMARTSA_LLM_API_KEY".into(), "fake-key-123".into());
    let merged = loader.load(&request).unwrap();
    assert_eq!(merged.api_key_var, "SMARTSA_LLM_API_KEY");
    assert_eq!(
        merged.api_key.map(|k| k.expose().to_owned()),
        Some("fake-key-123".into())
    );
}

#[test]
fn no_variable_means_no_api_key() {
    let loader = ConfigLoader::new(defaults_and_file(), Box::new(decoder_ok()));
    let merged = loader.load(&LoadRequest::default()).unwrap();
    assert_eq!(merged.api_key, None);
    assert_eq!(merged.api_key_var, "SMARTSA_LLM_API_KEY");
}
