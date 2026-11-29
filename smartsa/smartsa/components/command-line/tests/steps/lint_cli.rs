//! Steps of the lint-cli capability, shared by the slice and component targets.

use cucumber::{given, then, when};

use super::world::CliWorld;

const ESCAPE: &str = "\u{1b}[";

/// Every check mode and every option the help must list.
const OPTIONS: [&str; 36] = [
    "--base",
    "--range",
    "--uncommitted",
    "--staged",
    "--unstaged",
    "--last-commit",
    "--diff-file",
    "--all",
    "--config",
    "-c,",
    "--set",
    "--model",
    "--temperature",
    "--exclude",
    "--only-changed-lines",
    "--llm-url",
    "--llm-timeout",
    "--llm-retries",
    "--parallel",
    "-j,",
    "--fail-on",
    "--color",
    "--no-color",
    "--no-cache",
    "--cache-dir",
    "--rule",
    "--skip-rule",
    "--print-config",
    "--dry-run",
    "--quiet",
    "--verbose",
    "--format",
    "--help",
    "-h,",
    "--version",
    "-V,",
];

const ALLOWED_FAILURE_LEVELS: &str = "error, warning, hint, never";

fn valid_fixture(base: &str, base_origin: &str, rules: &[&str]) -> String {
    format!(
        "base: {base}\nbase_origin: {base_origin}\nrules: {}\n",
        rules.join(", ")
    )
}

#[given("a project with a valid settings file")]
fn valid_project(world: &mut CliWorld) {
    world.rules = vec!["N01".into(), "D01".into()];
    world.fixture = Some(valid_fixture("main", "default", &["N01", "D01"]));
}

#[given(expr = "a project whose settings file sets the base branch to {word}")]
fn project_with_base(world: &mut CliWorld, base: String) {
    world.rules = vec!["N01".into(), "D01".into()];
    world.fixture = Some(valid_fixture(&base, "smartsa.yaml", &["N01", "D01"]));
}

/// Adds fixture lines, starting a valid settings file when there is none.
fn add_lines(world: &mut CliWorld, lines: &str) {
    let fixture = world
        .fixture
        .get_or_insert_with(|| "base: main\nbase_origin: default\n".to_owned());
    fixture.push_str(lines);
}

#[given("a git repository whose last commit changes a Go method")]
fn changes_a_go_method(world: &mut CliWorld) {
    add_lines(
        world,
        "piece: src/billing/invoice.go | go | method | TotalFor | 12 | 30\n",
    );
}

#[given("a settings file that turns on no rule")]
fn no_rule_on(world: &mut CliWorld) {
    add_lines(world, "rules: N01, D01\n");
    world.rules = vec!["N01".into(), "D01".into()];
}

#[given("a project with a broken settings file")]
fn broken_project(world: &mut CliWorld) {
    world.fixture = Some(
        "error: smartsa.yaml: rules.N01.severity: bad value fatal\n\
         hint: use one of: error, warning, hint\n"
            .into(),
    );
}

#[given("a folder with no settings file")]
fn no_settings_file(world: &mut CliWorld) {
    world.fixture = None;
}

#[when("the user starts a run with two check modes at once")]
fn two_modes(world: &mut CliWorld) {
    world.expected = vec!["--staged".into(), "--last-commit".into()];
    world.run(&["--staged", "--last-commit"]);
}

#[when("the user asks for the merged settings with no check mode")]
fn merged_settings(world: &mut CliWorld) {
    world.run(&["--print-config"]);
}

#[when("the user asks for the merged settings with a diff read from standard input")]
fn merged_settings_from_stdin(world: &mut CliWorld) {
    world.stdin = "diff --git a/Fake.java b/Fake.java\n".into();
    world.run(&["--print-config", "--diff-file", "-"]);
}

#[when("the user gives a range that is not two refs joined by two dots")]
fn bad_range(world: &mut CliWorld) {
    world.run(&["--range", "main"]);
}

#[when("the user asks for help")]
fn help(world: &mut CliWorld) {
    world.run(&["--help"]);
}

#[when("the user asks for the version")]
fn version(world: &mut CliWorld) {
    world.run(&["--version"]);
}

/// The release version: `[workspace.package] version` of the code workspace.
const RELEASE_VERSION: &str = env!("CARGO_PKG_VERSION");

#[then(expr = "the output is the name {word} and the version of the release")]
fn name_and_version(world: &mut CliWorld, name: String) {
    assert_eq!(world.stdout.trim_end(), format!("{name} {RELEASE_VERSION}"));
}

#[when("the user passes an option smartsa does not know")]
fn unknown_option(world: &mut CliWorld) {
    world.expected = vec!["--frobnicate".into()];
    world.run(&["--frobnicate"]);
}

#[when(expr = "the user sets the failure level to {word}")]
fn failure_level(world: &mut CliWorld, level: String) {
    world.expected = vec![level.clone()];
    world.run(&["--fail-on", &level]);
}

#[when(expr = "the user asks to run only the rule {word}")]
fn only_rule(world: &mut CliWorld, id: String) {
    world.run(&["--rule", &id]);
}

#[when(expr = "the user turns off the prefix {word} for the run")]
fn skip_prefix(world: &mut CliWorld, prefix: String) {
    world.run(&["--skip-rule", &prefix]);
}

#[when("the user checks the last commit")]
fn check_last_commit(world: &mut CliWorld) {
    world.run(&["--last-commit"]);
}

#[when("the user starts a run with the error stream sent to a file")]
fn piped_run(world: &mut CliWorld) {
    world.run(&[]);
}

#[when("the user starts a run with colour set to always and the error stream sent to a file")]
fn forced_colour_run(world: &mut CliWorld) {
    world.run(&["--color", "always"]);
}

#[then(expr = "the run fails with exit code {int}")]
fn fails_with(world: &mut CliWorld, code: i32) {
    assert_eq!(world.code, Some(code), "stderr: {}", world.stderr);
}

#[then(expr = "the run exits with code {int}")]
fn exits_with(world: &mut CliWorld, code: i32) {
    assert_eq!(world.code, Some(code), "stderr: {}", world.stderr);
}

#[then("the error output names the two modes that clash")]
fn names_both_modes(world: &mut CliWorld) {
    for mode in &world.expected {
        assert!(
            world.stderr.contains(mode.as_str()),
            "{mode} in {}",
            world.stderr
        );
    }
}

#[then(expr = "the output shows the mode as the current branch against {word}")]
fn shows_branch_mode(world: &mut CliWorld, base: String) {
    let line = format!("mode: branch against {base} ");
    assert!(
        world.stdout.lines().any(|l| l.starts_with(&line)),
        "{line:?} in {}",
        world.stdout
    );
}

#[then("the output shows the mode as a diff from standard input")]
fn shows_stdin_mode(world: &mut CliWorld) {
    assert!(
        world
            .stdout
            .lines()
            .any(|l| l.starts_with("mode: diff from standard input ")),
        "{}",
        world.stdout
    );
}

#[then("the error output says how a range is written")]
fn says_how_a_range_is_written(world: &mut CliWorld) {
    assert!(world.stderr.contains("<a>..<b>"), "{}", world.stderr);
}

#[then("the output lists every check mode and every option")]
fn lists_every_option(world: &mut CliWorld) {
    for option in OPTIONS {
        assert!(
            world.stdout.contains(option),
            "{option} in {}",
            world.stdout
        );
    }
}

#[then("the error output has an error line naming the option and a hint line")]
fn error_line_names_the_option(world: &mut CliWorld) {
    error_and_hint(world, &world.expected.clone(), "");
}

#[then(
    "the error output has an error line naming the bad value and a hint line listing the allowed values"
)]
fn error_line_names_the_value(world: &mut CliWorld) {
    error_and_hint(world, &world.expected.clone(), ALLOWED_FAILURE_LEVELS);
}

/// An `error:` line holding each of `names` and a `hint:` line holding `hint`.
fn error_and_hint(world: &CliWorld, names: &[String], hint: &str) {
    let error = world
        .stderr
        .lines()
        .find(|l| l.starts_with("error: "))
        .unwrap_or_else(|| panic!("no error line in {:?}", world.stderr));
    for name in names {
        assert!(error.contains(name.as_str()), "{name} in {error}");
    }
    let hint_line = world
        .stderr
        .lines()
        .find(|l| l.starts_with("hint: "))
        .unwrap_or_else(|| panic!("no hint line in {:?}", world.stderr));
    assert!(hint_line.contains(hint), "{hint} in {hint_line}");
}

#[then("the standard output is empty")]
fn stdout_empty(world: &mut CliWorld) {
    assert_eq!(world.stdout, "");
}

#[then(expr = "the error output names the rule {word} and lists the available rule ids")]
fn names_the_rule(world: &mut CliWorld, id: String) {
    names_and_lists(world, &id);
}

#[then(expr = "the error output names {word} and lists the available rule ids")]
fn names_the_entry(world: &mut CliWorld, entry: String) {
    names_and_lists(world, &entry);
}

/// An `error:` line naming `entry` and the sorted available ids in the
/// error output.
fn names_and_lists(world: &CliWorld, entry: &str) {
    let error = world
        .stderr
        .lines()
        .find(|line| line.starts_with("error: "))
        .unwrap_or_else(|| panic!("no error line in {:?}", world.stderr));
    assert!(error.contains(entry), "{entry} in {error}");
    let mut available = world.rules.clone();
    available.sort();
    let available = available.join(", ");
    assert!(
        world.stderr.contains(&available),
        "{available} in {}",
        world.stderr
    );
}

#[then("the report says no findings")]
fn report_no_findings(world: &mut CliWorld) {
    assert!(world.stdout.contains("no findings"), "{}", world.stdout);
}

#[then("the error output holds one note that names the rules setting")]
fn one_note_on_rules(world: &mut CliWorld) {
    let notes: Vec<&str> = world
        .stderr
        .lines()
        .filter(|line| line.starts_with("note:"))
        .collect();
    assert_eq!(notes.len(), 1, "one note in {:?}", world.stderr);
    assert!(notes[0].contains("settings.rules"), "{}", notes[0]);
}

#[then("the error output holds no colour codes")]
fn no_colour(world: &mut CliWorld) {
    assert!(!world.stderr.is_empty(), "no error output");
    assert!(!world.stderr.contains(ESCAPE), "{:?}", world.stderr);
}

#[then("the error output holds colour codes")]
fn colour(world: &mut CliWorld) {
    assert!(world.stderr.contains(ESCAPE), "{:?}", world.stderr);
}
