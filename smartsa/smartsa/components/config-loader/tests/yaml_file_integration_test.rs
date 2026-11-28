//! The settings file layer over real temp files.

use std::fs;
use std::path::Path;

use config_loader::adapters::secondary::yaml_file::yaml_serde::fs_text_source::FsTextSource;
use config_loader::adapters::secondary::yaml_file::yaml_serde::yaml_file_layer::YamlFileLayer;
use config_loader::core::application::config_layer::ConfigLayer;
use config_loader::core::application::entry::Entry;
use config_loader::core::application::load_request::LoadRequest;
use config_loader::core::domain::config_error::ConfigError;
use config_loader::core::domain::origin::Origin;
use config_loader::core::domain::value::Value;
use tempfile::TempDir;

const VALID: &str = include_str!("fixtures/valid.smartsa.yaml");

fn folder_with(name: &str, text: &str) -> std::io::Result<TempDir> {
    let dir = tempfile::tempdir()?;
    let path = dir.path().join(name);
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)?;
    }
    fs::write(path, text)?;
    Ok(dir)
}

fn request(cwd: &Path) -> LoadRequest {
    LoadRequest {
        cwd: cwd.to_path_buf(),
        ..LoadRequest::default()
    }
}

fn load(request: &LoadRequest) -> Result<Vec<Entry>, ConfigError> {
    YamlFileLayer::new(Box::new(FsTextSource::new())).entries(request, &[])
}

fn find<'a>(entries: &'a [Entry], key: &str) -> Option<&'a Entry> {
    entries.iter().find(|e| e.key.to_string() == key)
}

#[test]
fn a_valid_file_gives_its_leaves_with_the_file_as_origin() {
    let dir = folder_with("smartsa.yaml", VALID).unwrap();
    let entries = load(&request(dir.path())).unwrap();
    let parallel = find(&entries, "settings.parallel").unwrap();
    assert_eq!(parallel.value, Value::Number("1".into()));
    assert_eq!(parallel.origin, Origin::File("smartsa.yaml".into()));
    assert!(find(&entries, "rules.N01.severity").is_some());
    assert!(find(&entries, "rules.D01.language_sets[0].languages").is_some());
    let template = find(&entries, "prompt_template").unwrap();
    assert!(matches!(&template.value, Value::Str(t) if t.starts_with("RULE: {name}\n")));
}

#[test]
fn a_missing_file_fails_as_not_found() {
    let dir = tempfile::tempdir().unwrap();
    let error = load(&request(dir.path())).unwrap_err();
    assert_eq!(
        error,
        ConfigError::NotFound {
            path: "./smartsa.yaml".into()
        }
    );
}

#[test]
fn the_config_flag_names_another_file() {
    let dir = folder_with("conf/other.yaml", VALID).unwrap();
    let mut req = request(dir.path());
    req.config_flag = Some("conf/other.yaml".into());
    req.env
        .insert("SMARTSA_CONFIG".into(), "ignored.yaml".into());
    let entries = load(&req).unwrap();
    let parallel = find(&entries, "settings.parallel").unwrap();
    assert_eq!(parallel.origin, Origin::File("conf/other.yaml".into()));
}

#[test]
fn the_config_variable_names_another_file_when_no_flag_does() {
    let dir = folder_with("env.yaml", VALID).unwrap();
    let mut req = request(dir.path());
    req.env.insert("SMARTSA_CONFIG".into(), "env.yaml".into());
    let entries = load(&req).unwrap();
    assert_eq!(
        find(&entries, "settings.parallel").unwrap().origin,
        Origin::File("env.yaml".into())
    );
}

#[test]
fn a_missing_named_file_fails_with_its_path() {
    let dir = tempfile::tempdir().unwrap();
    let mut req = request(dir.path());
    req.config_flag = Some("nowhere.yaml".into());
    let error = load(&req).unwrap_err();
    assert_eq!(error.text(), "no settings file nowhere.yaml");
}

#[test]
fn a_duplicate_rule_id_fails() {
    let dir = folder_with("smartsa.yaml", &VALID.replace("  - id: D01", "  - id: N01")).unwrap();
    let error = load(&request(dir.path())).unwrap_err();
    assert_eq!(
        error,
        ConfigError::DuplicateRuleId {
            id: "N01".into(),
            origin: Origin::File("smartsa.yaml".into()),
        }
    );
}

#[test]
fn an_api_key_in_the_file_fails() {
    let text = VALID.replace(
        "  parallel: 1\n",
        "  parallel: 1\n  llm_api_key: fake-key-in-file\n",
    );
    let dir = folder_with("smartsa.yaml", &text).unwrap();
    let error = load(&request(dir.path())).unwrap_err();
    assert!(
        matches!(error, ConfigError::ApiKeyInFile { .. }),
        "{error:?}"
    );
    assert!(
        error
            .hint()
            .contains("environment variable SMARTSA_LLM_API_KEY")
    );
    assert!(!error.text().contains("fake-key-in-file"));
}

#[test]
fn an_api_key_deep_in_the_file_fails_too() {
    let text = VALID.replace(
        "    votes: 1\n",
        "    votes: 1\n    api_key: fake-key-in-rule\n",
    );
    let dir = folder_with("smartsa.yaml", &text).unwrap();
    let error = load(&request(dir.path())).unwrap_err();
    assert!(
        matches!(error, ConfigError::ApiKeyInFile { .. }),
        "{error:?}"
    );
}

#[test]
fn text_that_is_not_yaml_fails_as_parse() {
    let dir = folder_with("smartsa.yaml", "settings: [unclosed\n").unwrap();
    let error = load(&request(dir.path())).unwrap_err();
    assert!(
        matches!(&error, ConfigError::Parse { origin, .. } if *origin == Origin::File("smartsa.yaml".into())),
        "{error:?}"
    );
}
