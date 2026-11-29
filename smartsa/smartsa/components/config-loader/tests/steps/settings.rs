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

/// The settings file names `paths` as its rule paths.
fn name_rule_paths(world: &mut SettingsWorld, paths: &[&str]) {
    world.edit_file(
        PARALLEL_LINE,
        &format!("{PARALLEL_LINE}  rule_paths: [{}]\n", paths.join(", ")),
    );
}

/// The invented rule P01 as a rule file of rule `id`.
fn rule_text(id: &str) -> String {
    P01_RULE.replacen("id: P01\n", &format!("id: {id}\n"), 1)
}

/// The rule P01 text with the line that starts with `prefix` replaced by
/// `line` (no line: removed).
fn rule_with_line(prefix: &str, line: Option<&str>) -> String {
    let mut found = false;
    let mut text = String::new();
    for current in P01_RULE.lines() {
        if !found && current.starts_with(prefix) {
            found = true;
            if let Some(line) = line {
                text.push_str(line);
                text.push('\n');
            }
            continue;
        }
        text.push_str(current);
        text.push('\n');
    }
    assert!(found, "the rule P01 holds no line {prefix:?}");
    text
}

/// `text` with its first line that starts with `prefix` replaced by `line`;
/// with no such line, `line` goes after the first line that starts with
/// `after`.
fn with_field(text: &str, prefix: &str, line: &str, after: &str) -> String {
    let lines: Vec<&str> = text.lines().collect();
    let mut out: Vec<&str> = Vec::new();
    if let Some(at) = lines.iter().position(|l| l.starts_with(prefix)) {
        out.extend(&lines[..at]);
        out.push(line);
        out.extend(&lines[at + 1..]);
    } else {
        let at = lines
            .iter()
            .position(|l| l.starts_with(after))
            .unwrap_or_else(|| panic!("the rule holds no line {after:?}"));
        out.extend(&lines[..=at]);
        out.push(line);
        out.extend(&lines[at + 1..]);
    }
    let mut joined = out.join("\n");
    joined.push('\n');
    joined
}

/// Asserts that the error names the rule file and every one of `parts`,
/// and is no unknown or missing field error.
fn assert_rule_check_error(world: &SettingsWorld, parts: &[&str]) {
    let text = world.error().text().to_owned();
    assert!(text.contains(&world.rule_path_of("P01")), "{text:?}");
    for part in parts {
        assert!(text.contains(part), "{text:?} names no {part}");
    }
    assert!(
        !text.contains("unknown"),
        "{text:?} is an unknown-field error"
    );
    assert!(
        !text.contains("missing"),
        "{text:?} is a missing-field error"
    );
}

/// The rule folder the steps call "that folder".
const RULE_FOLDER: &str = "rules";
/// The two rule folders of "two folders of rule files".
const TWO_FOLDERS: [&str; 2] = ["rules-a", "rules-b"];

/// The lines of the merged view that hold a field of rule `id`.
fn rule_field_lines(world: &SettingsWorld, id: &str) -> Vec<String> {
    let start = format!("rules.{id}.");
    world
        .view()
        .lines()
        .filter(|line| line.starts_with(&start))
        .map(str::to_owned)
        .collect()
}

/// Asserts that rule `id` is on and every field line shows `origin`.
fn assert_rule_from(world: &SettingsWorld, id: &str, origin: &str) {
    let lines = rule_field_lines(world, id);
    assert!(!lines.is_empty(), "rule {id} is not on:\n{}", world.view());
    for line in lines {
        assert!(
            line.ends_with(&format!("# from {origin}")),
            "{line:?} is not from {origin}"
        );
    }
}

// ---- Given ----

#[given(expr = "a folder of rule files with the rule {word} in a subfolder")]
fn folder_with_rule_in_subfolder(world: &mut SettingsWorld, id: String) {
    world.add_rule_file(&format!("{RULE_FOLDER}/team/{id}.yaml"), &rule_text(&id));
}

#[given(expr = "a folder of rule files that holds the rule {word}")]
fn folder_holds_rule(world: &mut SettingsWorld, id: String) {
    world.add_rule_file(&format!("{RULE_FOLDER}/{id}.yaml"), &rule_text(&id));
}

#[given(expr = "a folder of rule files with its own rule {word}")]
fn folder_with_own_rule(world: &mut SettingsWorld, id: String) {
    folder_holds_rule(world, id);
}

#[given(expr = "a folder of rule files with the rules {word} and {word}")]
fn folder_with_two_rules(world: &mut SettingsWorld, first: String, second: String) {
    folder_holds_rule(world, first);
    folder_holds_rule(world, second);
}

#[given(expr = "two folders of rule files that each hold the rule {word}")]
fn two_folders_with_rule(world: &mut SettingsWorld, id: String) {
    for folder in TWO_FOLDERS {
        world.add_rule_file(&format!("{folder}/{id}.yaml"), &rule_text(&id));
    }
}

#[given(expr = "a rule file of the rule {word} with no severity")]
fn rule_file_without_severity(world: &mut SettingsWorld, id: String) {
    assert_eq!(id, "P01", "the steps edit only the rule P01");
    world.add_rule_file("rules/P01.yaml", &rule_with_line("severity: ", None));
}

#[given(expr = "a rule file of the rule {word} with the severity {word}")]
fn rule_file_with_severity(world: &mut SettingsWorld, id: String, severity: String) {
    assert_eq!(id, "P01", "the steps edit only the rule P01");
    world.add_rule_file(
        "rules/P01.yaml",
        &rule_with_line("severity: ", Some(&format!("severity: {severity}"))),
    );
    world.expected = vec![severity];
}

#[given(expr = "a rule file of the rule {word} that lists {word} in two language sets")]
fn rule_file_language_in_two_sets(world: &mut SettingsWorld, id: String, language: String) {
    assert_eq!(id, "P01", "the steps edit only the rule P01");
    let set = format!(
        "  - languages: [{language}]\n    paths: null\n    name_regex: null\n    body_regex: null\n    skip_if_regex: null\n    pair_paths: null\n    examples: []"
    );
    world.add_rule_file(
        "rules/P01.yaml",
        &rule_with_line("language_sets:", Some(&format!("language_sets:\n{set}"))),
    );
}

#[given(expr = "a rule file of the rule {word} that pairs tested code and has the file scope")]
fn rule_file_pair_with_file_scope(world: &mut SettingsWorld, id: String) {
    assert_eq!(id, "P01", "the steps edit only the rule P01");
    let text = rule_with_line("scope: ", Some("scope: file"));
    let text = with_field(&text, "pair: ", "pair: tested_code", "callee_signatures: ");
    world.add_rule_file("rules/P01.yaml", &text);
}

#[given(expr = "a rule file of the rule {word} with no pair and a language set with pair paths")]
fn rule_file_pair_paths_without_pair(world: &mut SettingsWorld, id: String) {
    assert_eq!(id, "P01", "the steps edit only the rule P01");
    let text = with_field(
        P01_RULE,
        "    pair_paths: ",
        "    pair_paths: ['{dir}/{stem}.go']",
        "    skip_if_regex: ",
    );
    world.add_rule_file("rules/P01.yaml", &text);
}

#[given(
    expr = "a rule file of the rule {word} written for an earlier version, with no needs-message field"
)]
fn rule_file_without_needs_message(world: &mut SettingsWorld, id: String) {
    assert_eq!(id, "P01", "the steps edit only the rule P01");
    world.add_rule_file("rules/P01.yaml", &rule_with_line("needs_message: ", None));
}

#[given(
    expr = "a rule file of the rule {word} written for an earlier version, with no report-unchanged-lines field"
)]
fn rule_file_without_report_unchanged_lines(world: &mut SettingsWorld, id: String) {
    assert_eq!(id, "P01", "the steps edit only the rule P01");
    world.add_rule_file(
        "rules/P01.yaml",
        &rule_with_line("report_unchanged_lines: ", None),
    );
}

#[given(
    expr = "a rule file of the rule {word} with the package scope and a rule file of the rule {word} with the class change scope"
)]
fn rule_files_with_new_scopes(world: &mut SettingsWorld, first: String, second: String) {
    let scoped = |id: &str, scope: &str| {
        rule_text(id).replacen("scope: method\n", &format!("scope: {scope}\n"), 1)
    };
    world.add_rule_file(
        &format!("{RULE_FOLDER}/{first}.yaml"),
        &scoped(&first, "package"),
    );
    world.add_rule_file(
        &format!("{RULE_FOLDER}/{second}.yaml"),
        &scoped(&second, "class_change"),
    );
    world.expected = vec![first, second];
}

#[given("a settings file that names both as rule paths and turns them on")]
fn file_names_both_rule_files(world: &mut SettingsWorld) {
    let paths: Vec<String> = world.rule_files.keys().cloned().collect();
    let ids = world.expected.clone();
    world.valid_file();
    let paths: Vec<&str> = paths.iter().map(String::as_str).collect();
    name_rule_paths(world, &paths);
    let ids: Vec<&str> = ids.iter().map(String::as_str).collect();
    turn_on(world, &ids);
}

#[given(expr = "a rule file named for the rule {word} that holds the id {word}")]
fn rule_file_with_other_id(world: &mut SettingsWorld, name: String, id: String) {
    world.add_rule_file(&format!("rules/{name}.yaml"), &rule_text(&id));
    world.expected = vec![format!("rules/{name}.yaml"), name, id];
}

#[given("a settings file that names it as a rule path")]
fn file_names_the_rule_file(world: &mut SettingsWorld) {
    let path = world
        .rule_files
        .keys()
        .next()
        .cloned()
        .expect("a rule file to name");
    world.valid_file();
    name_rule_paths(world, &[&path]);
}

#[given("a settings file that names that folder as a rule path")]
fn file_names_the_folder(world: &mut SettingsWorld) {
    world.valid_file();
    name_rule_paths(world, &[RULE_FOLDER]);
}

#[given("a settings file that names both folders as rule paths")]
fn file_names_both_folders(world: &mut SettingsWorld) {
    world.valid_file();
    name_rule_paths(world, &TWO_FOLDERS);
}

#[given(
    expr = "a settings file that names that folder as a rule path and turns on the rule {word}"
)]
fn file_names_folder_and_rule(world: &mut SettingsWorld, id: String) {
    file_names_the_folder(world);
    turn_on(world, &[&id]);
}

#[given(
    expr = "a settings file that names that folder as a rule path and turns on the prefix {word}"
)]
fn file_names_folder_and_prefix(world: &mut SettingsWorld, prefix: String) {
    file_names_folder_and_rule(world, prefix);
}

#[given(
    expr = "a settings file that names that folder as a rule path and turns on the rules {word} and {word}"
)]
fn file_names_folder_and_rules(world: &mut SettingsWorld, first: String, second: String) {
    file_names_the_folder(world);
    turn_on(world, &[&first, &second]);
}

#[given("a settings file that names a rule path that does not exist")]
fn file_names_missing_path(world: &mut SettingsWorld) {
    world.valid_file();
    name_rule_paths(world, &["rules/missing"]);
    world.expected = vec!["rules/missing".into()];
}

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
    world.edit_file(
        PARALLEL_LINE,
        &format!("{PARALLEL_LINE}  fail_on: {level}\n"),
    );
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
    world.append_file(
        "prompt_template: |\n  RULE: {name}\n  {question}\n  CODE ({language}):\n  {code}\n",
    );
}

#[given("a settings file with no pair prompt template")]
fn file_without_pair_template(world: &mut SettingsWorld) {
    world.valid_file();
}

#[given("a settings file with its own pair prompt template")]
fn file_with_pair_template(world: &mut SettingsWorld) {
    world.valid_file();
    world.append_file(
        "pair_prompt_template: |\n  RULE: {name}\n  TEST:\n  {code}\n  TESTED:\n  {pair_code}\n",
    );
}

#[given("a settings file with its own change prompt template and no prompt template")]
fn file_with_change_template(world: &mut SettingsWorld) {
    world.valid_file();
    world.append_file(
        "change_prompt_template: |\n  RULE: {name}\n  MESSAGE: {message}\n  BEFORE:\n  {before}\n  AFTER:\n  {after}\n",
    );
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

#[then(
    regex = r"^the rule ([A-Z]+[0-9]+) is on, from (the environment|its built-in rule file|its file in that subfolder|its file in that folder)$"
)]
fn rule_on_from(world: &mut SettingsWorld, id: String, source: String) {
    assert!(
        rules_shown(world).contains(&id),
        "rule {id} is not on:\n{}",
        world.view()
    );
    let expected = if source.starts_with("its file in") {
        world.rule_path_of(&id)
    } else {
        format!("built-in {id}.yaml")
    };
    let (_, rule_origin) = world.shown(&format!("rules.{id}.name"));
    assert_eq!(rule_origin, expected);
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

#[then(expr = "the rules {word} and {word} are on")]
fn two_rules_on(world: &mut SettingsWorld, first: String, second: String) {
    let shown = rules_shown(world);
    for id in [first, second] {
        assert!(shown.contains(&id), "rule {id} is not on: {shown:?}");
    }
}

#[then("no built-in rule is on")]
fn no_built_in_rule(world: &mut SettingsWorld) {
    let view = world.view();
    assert!(
        !view.contains("# from built-in "),
        "a built-in rule is on:\n{view}"
    );
}

#[then(expr = "the output shows the fields of {word} from its built-in rule file")]
fn fields_from_built_in(world: &mut SettingsWorld, id: String) {
    assert_rule_from(world, &id, &format!("built-in {id}.yaml"));
}

#[then(expr = "the output shows the fields of {word} from its file in that folder")]
fn fields_from_folder(world: &mut SettingsWorld, id: String) {
    let path = world.rule_path_of(&id);
    assert_rule_from(world, &id, &path);
}

#[then("the output shows no field of any other rule")]
fn no_field_of_other_rules(world: &mut SettingsWorld) {
    let mut shown = rules_shown(world);
    shown.sort();
    assert_eq!(shown, ["N01", "P01"], "rules shown");
    let view = world.view();
    assert!(!view.contains(".enabled:"), "a rule shows enabled:\n{view}");
}

#[then("the error output names the missing path and its layer")]
fn names_missing_rule_path(world: &mut SettingsWorld) {
    let text = world.error().text().to_owned();
    assert!(text.contains(world.expected[0].as_str()), "{text:?}");
    assert!(text.contains(&world.file_name()), "{text:?}");
}

#[then("the error output names the severity as missing and the rule file")]
fn names_missing_rule_field(world: &mut SettingsWorld) {
    let text = world.error().text().to_owned();
    assert!(text.contains("severity"), "{text:?}");
    assert!(text.contains("missing"), "{text:?}");
    assert!(text.contains(&world.rule_path_of("P01")), "{text:?}");
}

#[then("the error output names the bad value and lists error, warning and hint")]
fn names_bad_rule_value(world: &mut SettingsWorld) {
    let error = world.error();
    let text = error.text().to_owned();
    assert!(text.contains(world.expected[0].as_str()), "{text:?}");
    assert!(text.contains(&world.rule_path_of("P01")), "{text:?}");
    assert!(
        error.hint().contains("error, warning, hint"),
        "{}",
        error.hint()
    );
}

#[then(expr = "the error output names the rule {word} and {word}")]
fn names_rule_and_language(world: &mut SettingsWorld, id: String, language: String) {
    let text = world.error().text().to_owned();
    assert!(text.contains(&id), "{text:?}");
    assert!(text.contains(&language), "{text:?}");
    assert!(text.contains(&world.rule_path_of(&id)), "{text:?}");
}

#[then("the error output names the file and both ids")]
fn names_file_and_both_ids(world: &mut SettingsWorld) {
    let text = world.error().text().to_owned();
    for part in &world.expected {
        assert!(text.contains(part.as_str()), "{text:?} names no {part}");
    }
}

#[then(expr = "the error output names the id {word}, the built-in rule file and the external one")]
fn names_clash_with_built_in(world: &mut SettingsWorld, id: String) {
    let text = world.error().text().to_owned();
    assert!(text.contains(&id), "{text:?}");
    assert!(text.contains(&format!("built-in {id}.yaml")), "{text:?}");
    assert!(text.contains(&world.rule_path_of(&id)), "{text:?}");
}

#[then(expr = "the error output names the id {word} and both files")]
fn names_clash_of_two_files(world: &mut SettingsWorld, id: String) {
    let text = world.error().text().to_owned();
    assert!(text.contains(&format!("the id {id}")), "{text:?}");
    for folder in TWO_FOLDERS {
        assert!(text.contains(&format!("{folder}/{id}.yaml")), "{text:?}");
    }
}

#[then(expr = "the error output names {word} and lists the available ids")]
fn names_entry_and_available_ids(world: &mut SettingsWorld, entry: String) {
    let error = world.error();
    let text = error.text().to_owned();
    assert!(
        text.contains(&format!("unknown rule or prefix {entry}")),
        "{text:?}"
    );
    assert!(text.contains(&world.file_name()), "{text:?}");
    assert_eq!(
        error.hint(),
        "use one of: C01, C06, D01, DD01, DD03, DD04, E03, J12, J13, J16, K01, K14, L05, L06, N01, N03, N04, N06, N09, N12, N13, N14, N19, P03, P08, S01, S03, S10, T01, T17, U02, U03, X01, X05, X08"
    );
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

#[then(expr = "the output shows the pair prompt template from {}")]
fn pair_template_from(world: &mut SettingsWorld, layer: String) {
    let (_, origin) = world.shown("pair_prompt_template");
    assert_layer(world, &origin, &layer);
}

#[then(expr = "the output shows that pair prompt template from {}")]
fn that_pair_template_from(world: &mut SettingsWorld, layer: String) {
    let (shown, origin) = world.shown("pair_prompt_template");
    assert_eq!(shown, "<5 lines>", "the pair prompt template shown");
    assert_layer(world, &origin, &layer);
}

#[then("the error output names the rule file, the pair field and the method scope")]
fn names_pair_and_method_scope(world: &mut SettingsWorld) {
    assert_rule_check_error(world, &["pair", "method"]);
}

#[then("the error output names the rule file and the pair paths field")]
fn names_pair_paths(world: &mut SettingsWorld) {
    assert_rule_check_error(world, &["pair_paths"]);
}

#[then(expr = "the output shows the change prompt template from {}")]
fn change_template_from(world: &mut SettingsWorld, layer: String) {
    let (_, origin) = world.shown("change_prompt_template");
    assert_layer(world, &origin, &layer);
}

#[then("the error output names the needs-message field as missing and the rule file")]
fn names_missing_needs_message(world: &mut SettingsWorld) {
    let text = world.error().text().to_owned();
    assert!(text.contains("needs_message"), "{text:?}");
    assert!(text.contains("missing"), "{text:?}");
    assert!(text.contains(&world.rule_path_of("P01")), "{text:?}");
}

#[then("the error output names the report-unchanged-lines field as missing and the rule file")]
fn names_missing_report_unchanged_lines(world: &mut SettingsWorld) {
    let text = world.error().text().to_owned();
    assert!(text.contains("report_unchanged_lines"), "{text:?}");
    assert!(text.contains("missing"), "{text:?}");
    assert!(text.contains(&world.rule_path_of("P01")), "{text:?}");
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
