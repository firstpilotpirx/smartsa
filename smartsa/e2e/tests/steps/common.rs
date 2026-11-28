use cucumber::{given, then, when};

use super::world::E2eWorld;

const ESC: &str = "\x1b[";

#[given("a project with a valid settings file")]
fn valid_settings_file(world: &mut E2eWorld) {
    world.copy_fixture("valid.smartsa.yaml", "smartsa.yaml");
}

#[given("a folder with no settings file")]
fn no_settings_file(_world: &mut E2eWorld) {}

#[given("the project's example settings file")]
fn example_settings_file(world: &mut E2eWorld) {
    world.copy_repo_file("docs/smartsa.example.yaml", "smartsa.yaml");
}

#[given(expr = "the fixture {string} as {string}")]
fn fixture_as(world: &mut E2eWorld, fixture: String, name: String) {
    world.copy_fixture(&fixture, &name);
}

#[given(expr = "the environment variable {string} holds {string}")]
fn env_variable(world: &mut E2eWorld, key: String, value: String) {
    world.set_env(&key, &value);
}

#[given(expr = "standard input holds the fixture {string}")]
fn stdin_fixture(world: &mut E2eWorld, fixture: String) {
    world.set_stdin_fixture(&fixture);
}

#[given("the error stream is sent to a file")]
fn stderr_to_file(world: &mut E2eWorld) {
    world.send_stderr_to_file();
}

#[when("the user starts a run")]
fn starts_run(world: &mut E2eWorld) {
    world.run(&[]);
}

#[when(expr = "the user runs smartsa with {string}")]
fn run_with(world: &mut E2eWorld, args: String) {
    let args: Vec<String> = args.split_whitespace().map(str::to_owned).collect();
    world.run(&args);
}

#[then("the run fails with exit code 2")]
fn fails_with_two(world: &mut E2eWorld) {
    assert_code(world, 2);
}

#[then(expr = "the run exits with code {int}")]
fn exits_with(world: &mut E2eWorld, code: i32) {
    assert_code(world, code);
}

#[then("the standard output is empty")]
fn stdout_empty(world: &mut E2eWorld) {
    let out = world.output();
    assert!(
        out.stdout.is_empty(),
        "stdout is not empty:\n{}",
        out.stdout
    );
}

#[then(expr = "the output contains {string}")]
fn stdout_contains(world: &mut E2eWorld, text: String) {
    let out = world.output();
    assert!(
        out.stdout.contains(&text),
        "stdout has no {text:?}:\n{}",
        out.stdout
    );
}

#[then(expr = "the output does not contain {string}")]
fn stdout_lacks(world: &mut E2eWorld, text: String) {
    let out = world.output();
    assert!(
        !out.stdout.contains(&text),
        "stdout has {text:?}:\n{}",
        out.stdout
    );
}

#[then(expr = "the error output contains {string}")]
fn stderr_contains(world: &mut E2eWorld, text: String) {
    let out = world.output();
    assert!(
        out.stderr.contains(&text),
        "stderr has no {text:?}:\n{}",
        out.stderr
    );
}

#[then("the error output holds no colour codes")]
fn stderr_plain(world: &mut E2eWorld) {
    let out = world.output();
    assert!(
        !out.stderr.contains(ESC),
        "stderr has colour codes:\n{:?}",
        out.stderr
    );
}

#[then("the error output holds colour codes")]
fn stderr_coloured(world: &mut E2eWorld) {
    let out = world.output();
    assert!(
        out.stderr.contains(ESC),
        "stderr has no colour codes:\n{:?}",
        out.stderr
    );
}

fn assert_code(world: &E2eWorld, code: i32) {
    let out = world.output();
    assert_eq!(
        out.code,
        Some(code),
        "exit code\nstdout:\n{}\nstderr:\n{}",
        out.stdout,
        out.stderr
    );
}
