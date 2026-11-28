//! The primary settings gateway, called in process, over a mocked use case.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use config_loader::core::application::load_config::LoadConfig;
use config_loader::core::application::load_request::LoadRequest;
use config_loader::core::application::loaded::Loaded;
use config_loader::core::domain::config_error::ConfigError;
use config_loader::{
    ColorChoice, ConfigLoaderConfig, FailOn, LanguageSetView, LineLimitView,
    SettingsFlag, SettingsGateway, SettingsRequest, TextSource,
};

const VALID: &str = include_str!("fixtures/valid.smartsa.yaml");

mockall::mock! {
    Loader {}
    impl LoadConfig for Loader {
        fn load(&self, request: &LoadRequest) -> Result<Loaded, ConfigError>;
    }
}

struct MemorySource(BTreeMap<PathBuf, String>);

impl TextSource for MemorySource {
    fn read(&self, path: &Path) -> Result<Option<String>, String> {
        Ok(self.0.get(path).cloned())
    }
}

fn cwd() -> PathBuf {
    PathBuf::from("/project")
}

/// A real merged result to hand back from the mock.
fn loaded_fixture() -> Result<Loaded, ConfigError> {
    let files = BTreeMap::from([(cwd().join("smartsa.yaml"), VALID.to_owned())]);
    let loader = ConfigLoaderConfig::loader(Box::new(MemorySource(files)));
    let request = LoadRequest {
        cwd: cwd(),
        ..LoadRequest::default()
    };
    loader.load(&request)
}

fn settings_request() -> SettingsRequest {
    SettingsRequest {
        cwd: cwd(),
        config_flag: Some("smartsa.yaml".into()),
        env: BTreeMap::from([("SMARTSA_BASE".to_owned(), "develop".to_owned())]),
        flags: vec![SettingsFlag {
            flag: "--llm-retries".into(),
            key: "settings.llm_retries".into(),
            value: "5".into(),
        }],
        sets: vec!["settings.lines.max=80".into()],
        only_rules: vec!["N01".into()],
        skip_rules: vec!["D01".into()],
    }
}

#[test]
fn the_request_reaches_the_use_case_field_by_field() {
    let mut loader = MockLoader::new();
    loader
        .expect_load()
        .withf(|r| {
            r.cwd == cwd()
                && r.config_flag.as_deref() == Some("smartsa.yaml")
                && r.env.get("SMARTSA_BASE").map(String::as_str) == Some("develop")
                && r.flags.len() == 1
                && r.flags[0].flag == "--llm-retries"
                && r.flags[0].key == "settings.llm_retries"
                && r.flags[0].value == "5"
                && r.sets == ["settings.lines.max=80"]
                && r.only_rules == ["N01"]
                && r.skip_rules == ["D01"]
        })
        .times(1)
        .returning(|_| {
            Err(ConfigError::UnknownRuleId {
                id: "X99".into(),
                known: vec!["N01".into(), "D01".into()],
            })
        });
    let gateway = SettingsGateway::new(Arc::new(loader));
    let error = gateway.load(&settings_request()).unwrap_err();
    assert_eq!(error.text(), "unknown rule X99");
    assert_eq!(error.hint(), "use one of: N01, D01");
}

#[test]
fn the_merged_settings_expose_what_other_components_read() {
    let fixture = loaded_fixture().unwrap();
    let mut loader = MockLoader::new();
    loader.expect_load().returning(move |_| Ok(fixture.clone()));
    let gateway = SettingsGateway::new(Arc::new(loader));
    let merged = gateway.load(&settings_request()).unwrap();
    assert_eq!(merged.base(), ("main".to_owned(), "default".to_owned()));
    assert_eq!(merged.fail_on(), FailOn::Error);
    assert_eq!(merged.color(), ColorChoice::Auto);
    assert_eq!(merged.rule_ids(), ["N01", "D01"]);
    let view = merged.print("branch against main", "smartsa.yaml");
    assert!(view.starts_with("mode: branch against main"), "{view}");
    assert!(view.contains("settings.base: main"), "{view}");
}

fn merged_fixture() -> Result<config_loader::MergedSettings, String> {
    let fixture = loaded_fixture().map_err(|error| format!("{error:?}"))?;
    let mut loader = MockLoader::new();
    loader.expect_load().returning(move |_| Ok(fixture.clone()));
    SettingsGateway::new(Arc::new(loader))
        .load(&settings_request())
        .map_err(|error| format!("{error:?}"))
}

#[test]
fn the_merged_settings_expose_the_exclude_paths_and_the_shared_lines() {
    let merged = merged_fixture().unwrap();
    assert_eq!(merged.exclude_paths(), ["**/generated/**", "**/build/**"]);
    assert_eq!(merged.lines(), LineLimitView { min: 3, max: 120 });
}

#[test]
fn the_merged_settings_expose_every_rule_in_file_order() {
    let rules = merged_fixture().unwrap().rules();
    let filters: Vec<_> = rules
        .iter()
        .map(|rule| {
            let sets: Vec<_> = rule
                .language_sets
                .iter()
                .map(|set| {
                    LanguageSetView {
                        examples: Vec::new(),
                        ..set.clone()
                    }
                })
                .collect();
            (
                rule.id.as_str(),
                rule.name.as_str(),
                rule.enabled,
                rule.scope.as_str(),
                rule.lines,
                rule.votes,
                sets,
            )
        })
        .collect();
    let expected = vec![
        (
            "N01",
            "Query method with a side effect",
            true,
            "method",
            None,
            1,
            vec![LanguageSetView {
                languages: vec!["java".into(), "typescript".into()],
                paths: None,
                name_regex: Some("^(get|find|is|has)[A-Z]".into()),
                body_regex: None,
                skip_if_regex: None,
                examples: Vec::new(),
            }],
        ),
        (
            "D01",
            "Documentation contradicts the code",
            true,
            "method",
            None,
            1,
            vec![LanguageSetView {
                languages: vec!["java".into()],
                paths: None,
                name_regex: None,
                body_regex: None,
                skip_if_regex: None,
                examples: Vec::new(),
            }],
        ),
    ];
    assert_eq!(filters, expected);
}

#[test]
fn the_rule_views_carry_what_the_checker_reads() {
    let rules = merged_fixture().unwrap().rules();
    let severities: Vec<_> = rules.iter().map(|rule| rule.severity.as_str()).collect();
    assert_eq!(severities, ["error", "warning"]);
    assert!(rules.iter().all(|rule| rule.quote_required));
    assert_eq!(
        rules[1].prompt.question,
        "Does the doc comment say something the code does not do?"
    );
}
