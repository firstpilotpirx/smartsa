use cucumber::{given, then, when};

use super::world::E2eWorld;

const SETTINGS: &str = "valid.smartsa.yaml";
const SETTINGS_FILE: &str = "smartsa.yaml";
const OTHER_PATH: &str = "conf/other.smartsa.yaml";
const FIXTURE_MODEL: &str = "  model: fake-model:1b";
const FIXTURE_PARALLEL: &str = "  parallel: 1";
/// The rule lines of the settings fixture.
const FIXTURE_RULE_PATHS: &str = "  rule_paths: []\n  rules: [N01, D01]";
const RULE_FOLDER: &str = "team-rules";
const P01_FIXTURE: &str = "rules/P01.yaml";
const API_KEY_VAR: &str = "SMARTSA_LLM_API_KEY";
const FAKE_API_KEY: &str = "fake-key-not-a-secret-0000";

fn run(world: &mut E2eWorld, args: &[&str]) {
    let args: Vec<String> = args.iter().map(|arg| (*arg).to_owned()).collect();
    world.run(&args);
}

/// Asserts the merged-settings line of `key` holds `value` and comes from `origin`.
fn assert_value(world: &E2eWorld, key: &str, value: &str, origin: &str) {
    let line = world.stdout_line(key);
    let (shown, from) = line
        .split_once("# from ")
        .unwrap_or_else(|| panic!("no origin on line {line:?}"));
    assert_eq!(shown.trim_end(), format!("{key}: {value}"), "line {line:?}");
    assert_eq!(from, origin, "line {line:?}");
}

fn assert_origin(world: &E2eWorld, key: &str, origin: &str) {
    let line = world.stdout_line(key);
    assert!(
        line.ends_with(&format!("# from {origin}")),
        "{key} is not from {origin}: {line:?}"
    );
}

#[given("a valid settings file")]
fn valid_settings(world: &mut E2eWorld) {
    world.copy_fixture(SETTINGS, SETTINGS_FILE);
}

#[given(expr = "a settings file that sets the model to {word}")]
fn file_sets_model(world: &mut E2eWorld, model: String) {
    world.write_fixture_with(
        SETTINGS,
        SETTINGS_FILE,
        FIXTURE_MODEL,
        &format!("  model: {model}"),
    );
}

#[given(expr = "a settings file that sets parallel to {int}")]
fn file_sets_parallel(world: &mut E2eWorld, parallel: u32) {
    world.write_fixture_with(
        SETTINGS,
        SETTINGS_FILE,
        FIXTURE_PARALLEL,
        &format!("  parallel: {parallel}"),
    );
}

#[given(expr = "a settings file at another path that sets parallel to {int}")]
fn other_file_sets_parallel(world: &mut E2eWorld, parallel: u32) {
    world.write_fixture_with(
        SETTINGS,
        OTHER_PATH,
        FIXTURE_PARALLEL,
        &format!("  parallel: {parallel}"),
    );
}

#[given(regex = r"^a folder of rule files (?:that holds|with) the rule P01$")]
fn rule_folder_p01(world: &mut E2eWorld) {
    world.copy_fixture(P01_FIXTURE, &format!("{RULE_FOLDER}/P01.yaml"));
}

#[given("a settings file that names that folder as a rule path and turns on the rules N01 and P01")]
fn file_names_folder(world: &mut E2eWorld) {
    world.write_fixture_with(
        SETTINGS,
        SETTINGS_FILE,
        FIXTURE_RULE_PATHS,
        &format!("  rule_paths: [{RULE_FOLDER}]\n  rules: [N01, P01]"),
    );
}

#[given(expr = "a settings file that turns on the rule {word} and names no rule path")]
fn file_turns_on_one(world: &mut E2eWorld, id: String) {
    world.write_fixture_with(
        SETTINGS,
        SETTINGS_FILE,
        FIXTURE_RULE_PATHS,
        &format!("  rule_paths: []\n  rules: [{id}]"),
    );
}

#[given("a settings file that names no rule path")]
fn file_no_rule_path(world: &mut E2eWorld) {
    world.write_fixture_with(
        SETTINGS,
        SETTINGS_FILE,
        FIXTURE_RULE_PATHS,
        "  rule_paths: []\n  rules: []",
    );
}

#[given("a settings file that turns on no rule")]
fn file_no_rule(world: &mut E2eWorld) {
    file_no_rule_path(world);
}

#[given(expr = "the {word} environment variable holds {word}")]
fn setting_variable(world: &mut E2eWorld, setting: String, value: String) {
    let var = match setting.as_str() {
        "model" => "SMARTSA_MODEL",
        "base" => "SMARTSA_BASE",
        other => panic!("no environment variable known for {other}"),
    };
    world.set_env(var, &value);
}

#[given("the API key environment variable holds a key")]
fn api_key_variable(world: &mut E2eWorld) {
    world.set_env(API_KEY_VAR, FAKE_API_KEY);
}

#[when("the user asks for the merged settings")]
fn merged(world: &mut E2eWorld) {
    run(world, &["--print-config"]);
}

#[when(expr = "the user asks for the merged settings with the model option set to {word}")]
fn merged_with_model(world: &mut E2eWorld, model: String) {
    run(world, &["--print-config", "--model", &model]);
}

#[when(expr = "the user asks for the merged settings with the retries option set to {int}")]
fn merged_with_retries(world: &mut E2eWorld, retries: u32) {
    run(
        world,
        &["--print-config", "--llm-retries", &retries.to_string()],
    );
}

#[when("the user asks for the merged settings and names that path")]
fn merged_with_path(world: &mut E2eWorld) {
    run(world, &["--print-config", "-c", OTHER_PATH]);
}

#[when(
    "the user asks for the merged settings with that folder as a rule path and only the rule P01"
)]
fn merged_with_rule_path(world: &mut E2eWorld) {
    run(
        world,
        &[
            "--print-config",
            "--rule-path",
            RULE_FOLDER,
            "--rule",
            "P01",
        ],
    );
}

#[when("the user checks the last commit")]
fn checks_last_commit(world: &mut E2eWorld) {
    run(world, &["--last-commit", "--no-cache"]);
}

#[when("the user starts a run with it")]
fn run_with_it(world: &mut E2eWorld) {
    // --print-config loads and checks the file but asks no model: the temp
    // folder is no git repository, so a full run would have nothing to read.
    run(world, &["--print-config"]);
}

#[then(expr = "the model is {word}, from the environment")]
fn model_from_env(world: &mut E2eWorld, model: String) {
    assert_value(world, "settings.model", &model, "env SMARTSA_MODEL");
}

#[then(expr = "the model is {word}, from the command line")]
fn model_from_flag(world: &mut E2eWorld, model: String) {
    assert_value(world, "settings.model", &model, "flag --model");
}

#[then(expr = "parallel is {int}, from that file")]
fn parallel_from_other_file(world: &mut E2eWorld, parallel: u32) {
    assert_value(
        world,
        "settings.parallel",
        &parallel.to_string(),
        OTHER_PATH,
    );
}

#[then("the error output names the missing file and the hint says how to create or name one")]
fn missing_file_error(world: &mut E2eWorld) {
    let stderr = &world.output().stderr;
    assert!(
        stderr.contains("error: no settings file ./smartsa.yaml"),
        "no missing-file error:\n{stderr}"
    );
    let hint = stderr
        .lines()
        .find(|line| line.starts_with("hint: "))
        .unwrap_or_else(|| panic!("no hint line:\n{stderr}"));
    assert!(
        hint.contains("create smartsa.yaml") && hint.contains("-c"),
        "hint: {hint}"
    );
}

/// The ids of the rules whose fields the merged view shows.
fn shown_rules(world: &E2eWorld) -> Vec<String> {
    let mut ids: Vec<String> = Vec::new();
    for line in world.output().stdout.lines() {
        if let Some(rest) = line.strip_prefix("rules.")
            && let Some((id, _)) = rest.split_once('.')
            && !ids.iter().any(|known| known == id)
        {
            ids.push(id.to_owned());
        }
    }
    ids
}

/// Asserts every field line of rule `id` comes from `origin`.
fn assert_rule_from(world: &E2eWorld, id: &str, origin: &str) {
    let stdout = &world.output().stdout;
    let prefix = format!("rules.{id}.");
    let lines: Vec<&str> = stdout.lines().filter(|l| l.starts_with(&prefix)).collect();
    assert!(!lines.is_empty(), "no field of {id}:\n{stdout}");
    for line in lines {
        assert!(
            line.ends_with(&format!("# from {origin}")),
            "{id} is not from {origin}: {line:?}"
        );
    }
    assert!(
        !stdout.contains(&format!("{prefix}enabled")),
        "an enabled field of {id}:\n{stdout}"
    );
}

#[then(
    regex = r"^the (?:output shows the fields of|rule) N01 (?:is on, )?from its built-in rule file$"
)]
fn n01_built_in(world: &mut E2eWorld) {
    assert_rule_from(world, "N01", "built-in N01.yaml");
}

#[then(
    regex = r"^the (?:output shows the fields of|rule) P01 (?:is on, )?from its file in that folder$"
)]
fn p01_from_folder(world: &mut E2eWorld) {
    assert_rule_from(world, "P01", &format!("{RULE_FOLDER}/P01.yaml"));
}

#[then(regex = r"^(?:the output shows no field of any other rule|no other rule is on)$")]
fn no_other_rule(world: &mut E2eWorld) {
    // Only the scenarios with a rule folder have the rule P01 at all.
    let expected: Vec<&str> = if world.path().join(RULE_FOLDER).is_dir() {
        vec!["N01", "P01"]
    } else {
        vec!["N01"]
    };
    assert_eq!(
        shown_rules(world),
        expected,
        "rules shown:\n{}",
        world.output().stdout
    );
}

#[then("the rule paths show that folder, from the command line")]
fn rule_paths_from_flag(world: &mut E2eWorld) {
    assert_value(
        world,
        "settings.rule_paths",
        &format!("[{RULE_FOLDER}]"),
        "flag --rule-path",
    );
}

#[then("the report says no findings")]
fn no_findings(world: &mut E2eWorld) {
    let out = world.output();
    assert!(
        out.stdout.contains("no findings"),
        "the report has no 'no findings':\nstdout:\n{}\nstderr:\n{}",
        out.stdout,
        out.stderr
    );
}

#[then("the error output holds one note that names the rules setting")]
fn one_note(world: &mut E2eWorld) {
    let stderr = &world.output().stderr;
    let notes: Vec<&str> = stderr.lines().filter(|l| l.starts_with("note: ")).collect();
    assert_eq!(notes.len(), 1, "notes:\n{stderr}");
    assert!(notes[0].contains("settings.rules"), "note: {}", notes[0]);
}

#[then("the output says the key is set and names its environment variable")]
fn key_is_set(world: &mut E2eWorld) {
    assert_value(world, "llm_api_key", "set", &format!("env {API_KEY_VAR}"));
}

#[then("the output does not hold the key's value")]
fn key_value_hidden(world: &mut E2eWorld) {
    let out = world.output();
    assert!(
        !out.stdout.contains(FAKE_API_KEY) && !out.stderr.contains(FAKE_API_KEY),
        "the key's value is shown"
    );
}

#[then(
    "the output shows parallel from the settings file, base from the environment, LLM retries from the command line and cache from the default"
)]
fn each_value_layer(world: &mut E2eWorld) {
    assert_value(world, "settings.parallel", "4", SETTINGS_FILE);
    assert_value(world, "settings.base", "develop", "env SMARTSA_BASE");
    assert_value(world, "settings.llm_retries", "5", "flag --llm-retries");
    assert_origin(world, "settings.cache", "default");
}
