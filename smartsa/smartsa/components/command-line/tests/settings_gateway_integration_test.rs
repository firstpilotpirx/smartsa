//! The secondary settings gateway against the real Config loader gateway,
//! over a temp folder with an invented settings file.

use std::collections::BTreeMap;
use std::path::Path;

use command_line::GatewaySettingsSource;
use command_line::core::application::named_setting::NamedSetting;
use command_line::core::application::run_command::RunCommand;
use command_line::core::application::run_failure::RunFailure;
use command_line::core::application::settings_source::SettingsSource;
use command_line::core::domain::language_filter::LanguageFilter;
use command_line::core::domain::line_limit::LineLimit;
use command_line::core::domain::rule_filter::RuleFilter;
use command_line::core::domain::rule_prompt::RulePrompt;
use config_loader::ConfigLoaderConfig;
use tempfile::TempDir;

const VALID: &str = include_str!("fixtures/valid.smartsa.yaml");
const RULE_P01: &str = include_str!("fixtures/rules/P01.yaml");
const RULE_Q01: &str = include_str!("fixtures/rules/Q01.yaml");

/// A temp project with the invented rule files under `rules/` and, given a
/// text, a `smartsa.yaml`.
fn project(text: Option<&str>) -> Result<TempDir, std::io::Error> {
    let dir = tempfile::tempdir()?;
    let rules = dir.path().join("rules");
    std::fs::create_dir(&rules)?;
    std::fs::write(rules.join("P01.yaml"), RULE_P01)?;
    std::fs::write(rules.join("Q01.yaml"), RULE_Q01)?;
    if let Some(text) = text {
        std::fs::write(dir.path().join("smartsa.yaml"), text)?;
    }
    Ok(dir)
}

fn command_in(dir: &Path) -> RunCommand {
    RunCommand {
        cwd: dir.to_path_buf(),
        ..RunCommand::default()
    }
}

fn source() -> GatewaySettingsSource {
    GatewaySettingsSource::new(ConfigLoaderConfig::real_gateway())
}

fn failure(result: Result<impl Sized, RunFailure>) -> RunFailure {
    match result {
        Ok(_) => RunFailure {
            text: "loaded".into(),
            hint: "loaded".into(),
        },
        Err(failure) => failure,
    }
}

#[test]
fn the_base_comes_from_the_default_when_no_layer_sets_it() {
    let dir = project(Some(VALID)).unwrap();
    let view = source().load(&command_in(dir.path())).unwrap();
    assert_eq!(view.base(), ("main".to_owned(), "default".to_owned()));
}

#[test]
fn the_environment_sets_the_base() {
    let dir = project(Some(VALID)).unwrap();
    let command = RunCommand {
        env: BTreeMap::from([("SMARTSA_BASE".to_owned(), "develop".to_owned())]),
        ..command_in(dir.path())
    };
    let view = source().load(&command).unwrap();
    assert_eq!(
        view.base(),
        ("develop".to_owned(), "env SMARTSA_BASE".to_owned())
    );
}

#[test]
fn a_named_option_beats_the_environment() {
    let dir = project(Some(VALID)).unwrap();
    let command = RunCommand {
        env: BTreeMap::from([("SMARTSA_BASE".to_owned(), "develop".to_owned())]),
        settings: vec![NamedSetting {
            flag: "--base".into(),
            key: "settings.base".into(),
            value: "\"feature\"".into(),
        }],
        ..command_in(dir.path())
    };
    let view = source().load(&command).unwrap();
    assert_eq!(
        view.base(),
        ("feature".to_owned(), "flag --base".to_owned())
    );
}

#[test]
fn the_view_prints_the_mode_line_first_and_each_value_s_layer() {
    let dir = project(Some(VALID)).unwrap();
    let command = RunCommand {
        sets: vec!["settings.parallel=4".into()],
        ..command_in(dir.path())
    };
    let view = source().load(&command).unwrap();
    let printed = view.print("branch against main", "default");
    let mut lines = printed.lines();
    let first = lines.next().unwrap_or_default();
    assert!(first.starts_with("mode: branch against main "), "{first}");
    assert!(first.ends_with("# from default"), "{first}");
    assert!(
        printed
            .lines()
            .any(|line| line.starts_with("settings.parallel: 4 ")
                && line.ends_with("# from flag --set")),
        "{printed}"
    );
}

#[test]
fn a_missing_settings_file_is_a_failure_with_its_hint() {
    let dir = project(None).unwrap();
    let failure = failure(source().load(&command_in(dir.path())));
    assert_eq!(failure.text, "no settings file ./smartsa.yaml");
    assert!(failure.hint.contains("-c"), "{}", failure.hint);
}

#[test]
fn another_settings_file_is_named_by_the_config_option() {
    let dir = project(None).unwrap();
    std::fs::write(dir.path().join("other.yaml"), VALID).unwrap();
    let command = RunCommand {
        config: Some("other.yaml".into()),
        ..command_in(dir.path())
    };
    assert!(source().load(&command).is_ok());
}

#[test]
fn an_unknown_rule_id_is_a_failure_listing_the_known_ids() {
    let dir = project(Some(VALID)).unwrap();
    let command = RunCommand {
        settings: vec![NamedSetting {
            flag: "--rule".into(),
            key: "settings.rules".into(),
            value: "[\"X99\"]".into(),
        }],
        ..command_in(dir.path())
    };
    let failure = failure(source().load(&command));
    assert_eq!(failure.text, "unknown rule or prefix X99 (from --rule)");
    assert!(failure.hint.contains("P01"), "{}", failure.hint);
    assert!(failure.hint.contains("Q01"), "{}", failure.hint);
}

#[test]
fn the_view_gives_the_exclude_paths_the_lines_and_every_rule() {
    let dir = project(Some(VALID)).unwrap();
    let view = source().load(&command_in(dir.path())).unwrap();
    assert_eq!(view.exclude_paths(), ["**/generated/**", "**/build/**"]);
    assert_eq!(view.lines(), LineLimit { min: 3, max: 120 });
    let rules = view.rules();
    let ids: Vec<&str> = rules.iter().map(|rule| rule.id.as_str()).collect();
    assert_eq!(ids, ["P01", "Q01"]);
    assert_eq!(
        rules[0],
        RuleFilter {
            id: "P01".into(),
            name: "Query method with a side effect".into(),
            severity: "error".into(),
            scope: "method".into(),
            lines: None,
            votes: 1,
            quote_required: true,
            needs_message: false,
            report_unchanged_lines: false,
            pair: None,
            prompt: RulePrompt {
                question: "The method name promises that it only reads data. \
                           Does the method change any state outside itself?\n"
                    .into(),
                violation_if: vec!["it writes to a database, file or object field".into()],
                not_violation: vec!["logging and metrics".into()],
            },
            language_sets: vec![LanguageFilter {
                languages: vec!["java".into(), "typescript".into()],
                paths: None,
                name_regex: Some("^(get|find|is|has)[A-Z]".into()),
                body_regex: None,
                skip_if_regex: None,
                pair_paths: None,
                examples: vec![],
            }],
        }
    );
}
