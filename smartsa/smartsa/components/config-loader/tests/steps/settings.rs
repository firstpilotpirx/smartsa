//! Steps of the settings capability. Every name of a key, variable or flag
//! lives here, never in the `.feature` files.

use cucumber::{given, then, when};

use super::world::SettingsWorld;

const FAKE_KEY: &str = "fake-key-7f3a9";
const TWO_GLOBS: &str = "[\"**/gen/**\", \"**/out/**\"]";
/// A rule body of the invented rule P01, as a rule file holds it.
const P01_RULE: &str = include_str!("../fixtures/rules/P01.yaml");
/// The settings line every settings fixture holds; new keys go after it.
const PARALLEL_LINE: &str = "  parallel: 1\n";

/// The key path a step's words name.
fn key_of(name: &str) -> &'static str {
    match name {
        "parallel" => "settings.parallel",
        "the LLM retries" => "settings.llm_retries",
        "the model" => "settings.model",
        "the upper line limit" => "settings.lines.max",
        "the lower line limit" => "settings.lines.min",
        "the excluded paths" => "settings.exclude_paths",
        "base" | "the base branch" => "settings.base",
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

/// The rule ids whose fields the merged view shows, in view order.
fn rules_shown(world: &SettingsWorld) -> Vec<String> {
    let mut ids: Vec<String> = Vec::new();
    for line in world.view().lines() {
        let Some(rest) = line.strip_prefix("rules.") else {
            continue;
        };
        let id = rest.split('.').next().unwrap_or_default().to_owned();
        if !ids.contains(&id) {
            ids.push(id);
        }
    }
    ids
}

/// The settings file turns on `ids` by the rules setting.
fn turn_on(world: &mut SettingsWorld, ids: &[&str]) {
    world.edit_file(
        PARALLEL_LINE,
        &format!("{PARALLEL_LINE}  rules: [{}]\n", ids.join(", ")),
    );
}

// ---- Given ----

#[given("a valid settings file")]
fn valid_file(world: &mut SettingsWorld) {
    world.valid_file();
}

#[given(expr = "a settings file that sets parallel to {int}")]
fn file_sets_parallel(world: &mut SettingsWorld, parallel: u32) {
    world.valid_file();
    world.edit_file(PARALLEL_LINE, &format!("  parallel: {parallel}\n"));
}

#[given(expr = "a settings file at another path that sets parallel to {int}")]
fn other_file_sets_parallel(world: &mut SettingsWorld, parallel: u32) {
    file_sets_parallel(world, parallel);
    world.move_file("conf/other.yaml");
}

#[given(expr = "a settings file in the folder of the run that sets the base branch to {word}")]
fn folder_file_sets_base(world: &mut SettingsWorld, base: String) {
    world.valid_file();
    world.edit_file(PARALLEL_LINE, &format!("{PARALLEL_LINE}  base: {base}\n"));
    world.keep_folder_file();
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

#[given(expr = "a settings file that turns on the rule {word}")]
fn file_turns_on_rule(world: &mut SettingsWorld, id: String) {
    world.valid_file();
    turn_on(world, &[&id]);
}

#[given(expr = "a settings file that turns on the rule {word} and names no rule path")]
fn file_turns_on_rule_no_path(world: &mut SettingsWorld, id: String) {
    file_turns_on_rule(world, id);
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

#[given(expr = "a settings file whose failure level is {word}")]
fn file_sets_fail_on(world: &mut SettingsWorld, level: String) {
    world.valid_file();
    world.edit_file(PARALLEL_LINE, &format!("{PARALLEL_LINE}  fail_on: {level}\n"));
    world.expected = vec![level];
}

#[given("a settings file that holds a list of rule bodies, as earlier versions did")]
fn file_with_rule_bodies(world: &mut SettingsWorld) {
    world.valid_file();
    let mut body = String::from("rules:\n");
    for (position, line) in P01_RULE.lines().filter(|l| !l.starts_with('#')).enumerate() {
        let lead = if position == 0 { "  - " } else { "    " };
        body.push_str(lead);
        body.push_str(line);
        body.push('\n');
    }
    world.append_file(&body);
}

#[given("a settings file with no prompt template")]
fn file_without_template(world: &mut SettingsWorld) {
    world.valid_file();
}

#[given("a settings file with its own prompt template")]
fn file_with_template(world: &mut SettingsWorld) {
    world.valid_file();
    world.append_file("prompt_template: |\n  RULE: {name}\n  {question}\n  CODE ({language}):\n  {code}\n");
}

#[given("a settings file that holds an API key")]
fn key_in_file(world: &mut SettingsWorld) {
    world.valid_file();
    world.edit_file(
        PARALLEL_LINE,
        &format!("{PARALLEL_LINE}  llm_api_key: {FAKE_KEY}\n"),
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

#[given(expr = "the rules environment variable holds a YAML list with the rule {word}")]
fn env_rules(world: &mut SettingsWorld, id: String) {
    world.env.insert("SMARTSA_RULES".into(), format!("[{id}]"));
}

#[given(expr = "an environment variable that names the severity of the rule {word}")]
fn env_rule_severity(world: &mut SettingsWorld, id: String) {
    let var = format!("SMARTSA_RULES__{id}__SEVERITY");
    world.env.insert(var.clone(), "warning".into());
    world.expected = vec![
        var.trim_start_matches("SMARTSA_").to_owned(),
        format!("env {var}"),
    ];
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

#[then(regex = r"^the rule ([A-Z]+[0-9]+) is on, from (the environment|its built-in rule file)$")]
fn rule_on_from(world: &mut SettingsWorld, id: String, source: String) {
    assert!(
        rules_shown(world).contains(&id),
        "rule {id} is not on:\n{}",
        world.view()
    );
    let (_, rule_origin) = world.shown(&format!("rules.{id}.name"));
    assert_eq!(rule_origin, format!("built-in {id}.yaml"));
    if source == "the environment" {
        let (list, origin) = world.shown("settings.rules");
        assert!(list.contains(&id), "settings.rules is {list}");
        assert_layer(world, &origin, "the environment");
    }
}

#[then(expr = "the rule {word} is off")]
fn rule_off(world: &mut SettingsWorld, id: String) {
    assert!(
        !rules_shown(world).contains(&id),
        "rule {id} is on:\n{}",
        world.view()
    );
}

#[then("no other rule is on")]
fn no_other_rule(world: &mut SettingsWorld) {
    let shown = rules_shown(world);
    assert_eq!(shown.len(), 1, "rules on: {shown:?}");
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

#[then(expr = "the output shows the prompt template from {}")]
fn template_from(world: &mut SettingsWorld, layer: String) {
    let (_, origin) = world.shown("prompt_template");
    assert_layer(world, &origin, &layer);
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
    assert!(text.contains("unknown"), "{text:?} names no unknown key");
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

#[then("the error output names the bad value and lists error, warning, hint and never")]
fn names_bad_fail_on(world: &mut SettingsWorld) {
    let error = world.error();
    assert!(
        error.text().contains(world.expected[0].as_str()),
        "{}",
        error.text()
    );
    assert!(
        error.hint().contains("error, warning, hint, never"),
        "{}",
        error.hint()
    );
}

#[then("the hint says that rules go into rule files and are turned on by the rules setting")]
fn hint_names_rule_files(world: &mut SettingsWorld) {
    let error = world.error();
    let text = error.text();
    assert!(text.contains(&world.file_name()), "{text}");
    assert!(text.contains("rules"), "{text}");
    let hint = error.hint();
    assert!(hint.contains("settings.rule_paths"), "{hint}");
    assert!(hint.contains("settings.rules"), "{hint}");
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
