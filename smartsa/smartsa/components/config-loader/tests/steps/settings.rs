//! Steps of the settings capability. Every name of a key, variable or flag
//! lives here, never in the `.feature` files.

use cucumber::{given, then, when};

use super::world::SettingsWorld;

const FAKE_KEY: &str = "fake-key-7f3a9";
const TWO_GLOBS: &str = "[\"**/gen/**\", \"**/out/**\"]";

/// The key path a step's words name.
fn key_of(name: &str) -> &'static str {
    match name {
        "parallel" => "settings.parallel",
        "the LLM retries" => "settings.llm_retries",
        "the model" => "settings.model",
        "the upper line limit" => "settings.lines.max",
        "the lower line limit" => "settings.lines.min",
        "the excluded paths" => "settings.exclude_paths",
        "base" => "settings.base",
        "cache" => "settings.cache",
        other => panic!("no key is known for {other:?}"),
    }
}

/// Asserts that `origin` (the text after `# from`) is the layer the words name.
fn assert_layer(world: &SettingsWorld, origin: &str, layer: &str) {
    let matches = match layer {
        "the settings file" | "that file" => origin == world.file_name(),
        "the default" => origin == "default",
        "the environment" => origin.starts_with("env "),
        "the command line" => origin.starts_with("flag "),
        other => panic!("no layer is known for {other:?}"),
    };
    assert!(matches, "expected {layer}, the view says from {origin}");
}

// ---- Given ----

#[given("a valid settings file")]
fn valid_file(world: &mut SettingsWorld) {
    world.valid_file();
}

#[given("a settings file with the rules N01 and D01, both enabled")]
fn rules_both_enabled(world: &mut SettingsWorld) {
    world.valid_file();
}

#[given(expr = "a settings file that sets parallel to {int}")]
fn file_sets_parallel(world: &mut SettingsWorld, parallel: u32) {
    world.valid_file();
    world.edit_file("  parallel: 1\n", &format!("  parallel: {parallel}\n"));
}

#[given(expr = "a settings file at another path that sets parallel to {int}")]
fn other_file_sets_parallel(world: &mut SettingsWorld, parallel: u32) {
    file_sets_parallel(world, parallel);
    world.move_file("conf/other.yaml");
}

#[given(expr = "a settings file that sets the model to {word}")]
fn file_sets_model(world: &mut SettingsWorld, model: String) {
    world.valid_file();
    world.edit_file("  model: fake-model:1b\n", &format!("  model: {model}\n"));
}

#[given(expr = "a settings file that sets the upper line limit to {int}")]
fn file_sets_upper_limit(world: &mut SettingsWorld, max: u32) {
    world.valid_file();
    world.edit_file(
        "  lines: {min: 3, max: 120}\n",
        &format!("  lines: {{min: 3, max: {max}}}\n"),
    );
}

#[given("a folder with no settings file")]
fn no_file(world: &mut SettingsWorld) {
    world.file = None;
}

#[given("the project's example settings file")]
fn example_file(world: &mut SettingsWorld) {
    world.example_file();
}

#[given("a settings file with a misspelled settings key")]
fn misspelled_key(world: &mut SettingsWorld) {
    world.valid_file();
    world.edit_file(
        "  model: fake-model:1b\n",
        "  model: fake-model:1b\n  modle: fake-model:2b\n",
    );
    world.expected = vec!["settings.modle".into()];
}

#[given(expr = "a settings file whose rule {word} has no severity")]
fn rule_without_severity(world: &mut SettingsWorld, id: String) {
    world.valid_file();
    world.edit_rule_line(&id, "    severity: ", None);
}

#[given(expr = "a settings file whose rule {word} has the severity {word}")]
fn rule_with_severity(world: &mut SettingsWorld, id: String, severity: String) {
    world.valid_file();
    world.edit_rule_line(
        &id,
        "    severity: ",
        Some(&format!("    severity: {severity}")),
    );
    world.expected = vec![severity];
}

#[given(expr = "a settings file whose rule {word} lists {word} in two language sets")]
fn language_in_two_sets(world: &mut SettingsWorld, id: String, language: String) {
    world.valid_file();
    let set = format!(
        "      - languages: [{language}]\n        paths: null\n        name_regex: null\n        body_regex: null\n        skip_if_regex: null\n        examples: []\n"
    );
    world.edit_rule_line(
        &id,
        "    language_sets:",
        Some(&format!("    language_sets:\n{set}{}", set.trim_end())),
    );
}

#[given(expr = "a settings file with two rules of the id {word}")]
fn duplicate_rule_id(world: &mut SettingsWorld, id: String) {
    world.valid_file();
    world.edit_file("  - id: N01\n", &format!("  - id: {id}\n"));
    world.edit_file("  - id: D01\n", &format!("  - id: {id}\n"));
}

#[given("a settings file that holds an API key")]
fn key_in_file(world: &mut SettingsWorld) {
    world.valid_file();
    world.edit_file(
        "  parallel: 1\n",
        &format!("  parallel: 1\n  llm_api_key: {FAKE_KEY}\n"),
    );
}

#[given(expr = "the model environment variable holds {word}")]
fn env_model(world: &mut SettingsWorld, model: String) {
    world.env.insert("SMARTSA_MODEL".into(), model);
}

#[given(expr = "the base environment variable holds {word}")]
fn env_base(world: &mut SettingsWorld, base: String) {
    world.env.insert("SMARTSA_BASE".into(), base);
}

#[given(expr = "the environment variable for the enabled field of rule {word} holds {word}")]
fn env_rule_enabled(world: &mut SettingsWorld, id: String, value: String) {
    world
        .env
        .insert(format!("SMARTSA_RULES__{id}__ENABLED"), value);
}

#[given("an environment variable with the smartsa prefix and a misspelled key")]
fn env_misspelled(world: &mut SettingsWorld) {
    world
        .env
        .insert("SMARTSA_MODLE".into(), "fake-model:2b".into());
    world.expected = vec!["MODLE".into(), "env SMARTSA_MODLE".into()];
}

#[given("the API key environment variable holds a key")]
fn env_api_key(world: &mut SettingsWorld) {
    world
        .env
        .insert("SMARTSA_LLM_API_KEY".into(), FAKE_KEY.into());
}

// ---- When ----

#[when("the user asks for the merged settings")]
fn ask_merged(world: &mut SettingsWorld) {
    world.load();
}

#[when("the user starts a run")]
fn start_run(world: &mut SettingsWorld) {
    world.load();
}

#[when("the user starts a run with it")]
fn start_run_with_it(world: &mut SettingsWorld) {
    world.load();
}

#[when("the user asks for the merged settings and names that path")]
fn ask_merged_naming_path(world: &mut SettingsWorld) {
    world.config_flag = Some(world.file_name());
    world.load();
}

#[when(expr = "the user asks for the merged settings with the model option set to {word}")]
fn ask_merged_with_model(world: &mut SettingsWorld, model: String) {
    world.add_flag("--model", "settings.model", &model);
    world.load();
}

#[when(expr = "the user asks for the merged settings with the retries option set to {int}")]
fn ask_merged_with_retries(world: &mut SettingsWorld, retries: u32) {
    world.add_flag(
        "--llm-retries",
        "settings.llm_retries",
        &retries.to_string(),
    );
    world.load();
}

#[when(
    expr = "the user asks for the merged settings with a generic set option for the upper line limit of {int}"
)]
fn ask_merged_with_set_limit(world: &mut SettingsWorld, max: u32) {
    world.sets.push(format!("settings.lines.max={max}"));
    world.load();
}

#[when(
    "the user asks for the merged settings with the excluded paths set to a YAML list of two globs"
)]
fn ask_merged_with_globs(world: &mut SettingsWorld) {
    world
        .sets
        .push(format!("settings.exclude_paths={TWO_GLOBS}"));
    world.load();
}

// ---- Then ----

#[then(
    regex = r"^([a-zA-Z ]+) (?:is|are) (.+), from (the settings file|that file|the default|the environment|the command line)$"
)]
fn value_from_layer(world: &mut SettingsWorld, name: String, value: String, layer: String) {
    let (shown, origin) = world.shown(key_of(&name));
    let expected = if value == "those two globs" {
        TWO_GLOBS.to_owned()
    } else {
        value
    };
    assert_eq!(shown, expected, "the value of {name}");
    assert_layer(world, &origin, &layer);
}

#[then(
    regex = r"^rule ([A-Z][0-9]+) (?:is|stays) (enabled|disabled), from (the settings file|the environment|the command line)$"
)]
fn rule_enabled_from_layer(world: &mut SettingsWorld, id: String, state: String, layer: String) {
    let (shown, origin) = world.shown(&format!("rules.{id}.enabled"));
    let expected = if state == "enabled" { "true" } else { "false" };
    assert_eq!(shown, expected, "rule {id} enabled");
    assert_layer(world, &origin, &layer);
}

#[then("the lower line limit keeps its file value")]
fn lower_limit_from_file(world: &mut SettingsWorld) {
    let (shown, origin) = world.shown(key_of("the lower line limit"));
    assert_eq!(shown, "3");
    assert_layer(world, &origin, "the settings file");
}

#[then(
    "the output shows parallel from the settings file, base from the environment, LLM retries from the command line and cache from the default"
)]
fn each_value_its_layer(world: &mut SettingsWorld) {
    for (name, layer) in [
        ("parallel", "the settings file"),
        ("base", "the environment"),
        ("the LLM retries", "the command line"),
        ("cache", "the default"),
    ] {
        let (_, origin) = world.shown(key_of(name));
        assert_layer(world, &origin, layer);
    }
}

#[then("the run fails with exit code 2")]
fn run_fails(world: &mut SettingsWorld) {
    world.error();
}

#[then("the run exits with code 0")]
fn run_passes(world: &mut SettingsWorld) {
    world.view();
}

#[then("the error output names the unknown key and the environment as its layer")]
fn names_unknown_env_key(world: &mut SettingsWorld) {
    let text = world.error().text().to_owned();
    for part in &world.expected {
        assert!(text.contains(part.as_str()), "{text:?} names no {part}");
    }
}

#[then("the error output names the missing file and the hint says how to create or name one")]
fn names_missing_file(world: &mut SettingsWorld) {
    let error = world.error();
    assert!(error.text().contains("smartsa.yaml"), "{}", error.text());
    assert!(error.hint().contains("create"), "{}", error.hint());
    assert!(error.hint().contains("-c"), "{}", error.hint());
}

#[then("the error output names the misspelled key and the settings file")]
fn names_misspelled_key(world: &mut SettingsWorld) {
    let text = world.error().text().to_owned();
    assert!(text.contains(world.expected[0].as_str()), "{text}");
    assert!(text.contains(&world.file_name()), "{text}");
}

#[then(expr = "the error output names the severity of rule {word} as missing")]
fn names_missing_severity(world: &mut SettingsWorld, id: String) {
    let text = world.error().text();
    assert!(text.contains(&format!("rules.{id}.severity")), "{text}");
    assert!(text.contains("missing"), "{text}");
}

#[then("the error output names the bad value and lists error, warning and hint")]
fn names_bad_value(world: &mut SettingsWorld) {
    let error = world.error();
    assert!(
        error.text().contains(world.expected[0].as_str()),
        "{}",
        error.text()
    );
    assert!(
        error.hint().contains("error, warning, hint"),
        "{}",
        error.hint()
    );
}

#[then(expr = "the error output names rule {word} and {word}")]
fn names_rule_and_language(world: &mut SettingsWorld, id: String, language: String) {
    let text = world.error().text();
    assert!(text.contains(&id), "{text}");
    assert!(text.contains(&language), "{text}");
}

#[then(expr = "the error output names the id {word}")]
fn names_rule_id(world: &mut SettingsWorld, id: String) {
    let text = world.error().text();
    assert!(text.contains(&id), "{text}");
}

#[then("the hint says to put the key in an environment variable")]
fn hint_names_env_variable(world: &mut SettingsWorld) {
    let error = world.error();
    assert!(
        error.hint().contains("environment variable"),
        "{}",
        error.hint()
    );
    assert!(!error.text().contains(FAKE_KEY), "{}", error.text());
}

#[then("the output says the key is set and names its environment variable")]
fn key_is_set(world: &mut SettingsWorld) {
    let (shown, origin) = world.shown("llm_api_key");
    assert_eq!(shown, "set");
    assert_eq!(origin, "env SMARTSA_LLM_API_KEY");
}

#[then("the output does not hold the key's value")]
fn key_not_shown(world: &mut SettingsWorld) {
    let view = world.view();
    assert!(!view.contains(FAKE_KEY), "{view}");
    assert!(!world.file_text().contains(FAKE_KEY));
}
