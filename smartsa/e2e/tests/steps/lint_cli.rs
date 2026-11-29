use cucumber::{given, then, when};

use super::world::E2eWorld;

const SETTINGS: &str = "valid.smartsa.yaml";
const STDIN_DIFF: &str = "branch.diff";
const UNKNOWN_OPTION: &str = "--frobnicate";
const CLASHING_MODES: [&str; 2] = ["--staged", "--last-commit"];

/// Every check mode and every option the help must list.
const HELP_OPTIONS: [&str; 34] = [
    "--base <REF>",
    "--range <A..B>",
    "--uncommitted",
    "--staged",
    "--unstaged",
    "--last-commit",
    "--diff-file <PATH>",
    "--all",
    "-c, --config <PATH>",
    "--set <KEY=VALUE>",
    "--model <NAME>",
    "--temperature <T>",
    "--exclude <GLOB>",
    "--only-changed-lines",
    "--llm-url <URL>",
    "--llm-timeout <SECS>",
    "--llm-retries <N>",
    "-j, --parallel <N>",
    "--fail-on <LEVEL>",
    "--color <WHEN>",
    "--no-color",
    "--no-cache",
    "--cache-dir <PATH>",
    "--rule-path <PATH>",
    "--rule <ID>",
    "--skip-rule <ID>",
    "--print-config",
    "--dry-run",
    "-q, --quiet",
    "-v, --verbose",
    "--format <FORMAT>",
    "-h, --help",
    "-V, --version",
    "Usage: smartsa [OPTIONS]",
];

fn run(world: &mut E2eWorld, args: &[&str]) {
    let args: Vec<String> = args.iter().map(|arg| (*arg).to_owned()).collect();
    world.run(&args);
}

#[given("a project with a broken settings file")]
fn broken_settings_file(world: &mut E2eWorld) {
    world.write_fixture_with(
        SETTINGS,
        "smartsa.yaml",
        "fail_on: error",
        "fail_on: fatal",
    );
}

#[when("the user starts a run with two check modes at once")]
fn two_modes(world: &mut E2eWorld) {
    run(world, &CLASHING_MODES);
}

#[when("the user asks for the merged settings with a diff read from standard input")]
fn merged_with_stdin_diff(world: &mut E2eWorld) {
    world.set_stdin_fixture(STDIN_DIFF);
    run(world, &["--print-config", "--diff-file", "-"]);
}

#[when("the user asks for help")]
fn asks_for_help(world: &mut E2eWorld) {
    run(world, &["--help"]);
}

#[when("the user asks for the version")]
fn asks_for_version(world: &mut E2eWorld) {
    run(world, &["--version"]);
}

/// The code workspace's manifest, which holds the release version.
const CODE_MANIFEST: &str = include_str!("../../../smartsa/Cargo.toml");

/// `[workspace.package] version` of the code workspace.
fn release_version() -> String {
    let mut in_package = false;
    for line in CODE_MANIFEST.lines() {
        let line = line.trim();
        if line.starts_with('[') {
            in_package = line == "[workspace.package]";
        } else if in_package && let Some(rest) = line.strip_prefix("version") {
            let value = rest.trim_start().trim_start_matches('=').trim();
            return value.trim_matches('"').to_owned();
        }
    }
    panic!("no [workspace.package] version in smartsa/smartsa/Cargo.toml");
}

#[then(expr = "the output is the name {word} and the version of the release")]
fn name_and_version(world: &mut E2eWorld, name: String) {
    let stdout = &world.output().stdout;
    assert_eq!(stdout.trim_end(), format!("{name} {}", release_version()));
}

#[when("the user passes an option smartsa does not know")]
fn unknown_option(world: &mut E2eWorld) {
    run(world, &[UNKNOWN_OPTION]);
}

#[when("the user starts a run with the error stream sent to a file")]
fn run_stderr_to_file(world: &mut E2eWorld) {
    world.send_stderr_to_file();
    run(world, &[]);
}

#[when("the user starts a run with colour set to always and the error stream sent to a file")]
fn run_forced_colour(world: &mut E2eWorld) {
    world.send_stderr_to_file();
    run(world, &["--color", "always"]);
}

#[then("the error output names the two modes that clash")]
fn names_clashing_modes(world: &mut E2eWorld) {
    let stderr = &world.output().stderr;
    for mode in CLASHING_MODES {
        assert!(stderr.contains(mode), "stderr has no {mode}:\n{stderr}");
    }
}

#[then("the output shows the mode as a diff from standard input")]
fn mode_is_stdin(world: &mut E2eWorld) {
    let line = world.stdout_line("mode");
    assert!(
        line.starts_with("mode: diff from standard input"),
        "mode line: {line}"
    );
}

#[then("the output lists every check mode and every option")]
fn help_lists_options(world: &mut E2eWorld) {
    let stdout = &world.output().stdout;
    for option in HELP_OPTIONS {
        assert!(stdout.contains(option), "help has no {option}:\n{stdout}");
    }
}

#[then("the error output has an error line naming the option and a hint line")]
fn error_names_option(world: &mut E2eWorld) {
    let stderr = &world.output().stderr;
    assert!(
        stderr
            .lines()
            .any(|line| line.starts_with("error: ") && line.contains(UNKNOWN_OPTION)),
        "no error line naming {UNKNOWN_OPTION}:\n{stderr}"
    );
    assert!(
        stderr.lines().any(|line| line.starts_with("hint: ")),
        "no hint line:\n{stderr}"
    );
}
