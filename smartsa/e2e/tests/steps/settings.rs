use cucumber::{given, then, when};

use super::world::E2eWorld;

const SETTINGS: &str = "valid.smartsa.yaml";
const SETTINGS_FILE: &str = "smartsa.yaml";
const OTHER_PATH: &str = "conf/other.smartsa.yaml";
const FIXTURE_MODEL: &str = "  model: fake-model:1b";
const FIXTURE_PARALLEL: &str = "  parallel: 1";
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
