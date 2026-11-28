//! The clap adapter over its real transport: the `cli_it` test binary, run
//! as a process, with a mocked use case that prints the parsed run command.

use assert_cmd::Command;

const HELP: &str = include_str!("fixtures/help.txt");

fn cli_it() -> Command {
    let mut command = Command::new(env!("CARGO_BIN_EXE_cli_it"));
    command
        .env_remove("CLI_IT_FAIL")
        .env_remove("NO_COLOR")
        .env_remove("FORCE_COLOR")
        .env_remove("SMARTSA_COLOR");
    command
}

struct Output {
    code: Option<i32>,
    stdout: String,
    stderr: String,
}

fn run(args: &[&str]) -> Output {
    run_with(&mut cli_it(), args)
}

fn run_with(command: &mut Command, args: &[&str]) -> Output {
    let output = command.args(args).output();
    output.map_or_else(
        |error| Output {
            code: None,
            stdout: String::new(),
            stderr: format!("cli_it did not start: {error}"),
        },
        |output| Output {
            code: output.status.code(),
            stdout: String::from_utf8_lossy(&output.stdout).into_owned(),
            stderr: String::from_utf8_lossy(&output.stderr).into_owned(),
        },
    )
}

#[test]
fn help_is_the_agreed_text_on_stdout_with_exit_zero() {
    for flag in ["--help", "-h"] {
        let out = run(&[flag]);
        assert_eq!(out.code, Some(0), "{flag}");
        assert_eq!(out.stdout, HELP, "{flag}");
        assert_eq!(out.stderr, "", "{flag}");
    }
}

#[test]
fn version_is_the_name_and_the_package_version_on_stdout() {
    for flag in ["--version", "-V"] {
        let out = run(&[flag]);
        assert_eq!(out.code, Some(0), "{flag}");
        assert_eq!(
            out.stdout,
            format!("smartsa {}\n", env!("CARGO_PKG_VERSION")),
            "{flag}"
        );
        assert_eq!(out.stderr, "", "{flag}");
    }
}

#[test]
fn an_unknown_option_fails_with_its_name_and_the_generic_hint() {
    let out = run(&["--frobnicate"]);
    assert_eq!(out.code, Some(2));
    assert_eq!(out.stdout, "");
    assert_eq!(
        out.stderr,
        "error: unknown option --frobnicate\nhint: run smartsa --help to see every option\n"
    );
}

#[test]
fn a_bad_failure_level_lists_the_allowed_values() {
    let out = run(&["--fail-on", "fatal"]);
    assert_eq!(out.code, Some(2));
    assert_eq!(out.stdout, "");
    assert_eq!(
        out.stderr,
        "error: bad value fatal for --fail-on\nhint: use one of: error, warning, hint, never\n"
    );
}

#[test]
fn two_modes_are_refused_naming_both() {
    let out = run(&["--staged", "--last-commit"]);
    assert_eq!(out.code, Some(2));
    assert_eq!(out.stdout, "");
    assert_eq!(
        out.stderr,
        "error: --staged and --last-commit cannot be used together\n\
         hint: pick one mode; run smartsa --help to see them\n"
    );
}

#[test]
fn a_bad_range_says_how_a_range_is_written() {
    let out = run(&["--range", "main"]);
    assert_eq!(out.code, Some(2));
    assert_eq!(out.stdout, "");
    assert!(
        out.stderr
            .starts_with("error: bad value main for --range\nhint: "),
        "{}",
        out.stderr
    );
    assert!(out.stderr.contains("<a>..<b>"), "{}", out.stderr);
}

#[test]
fn a_dash_diff_file_is_the_stdin_mode() {
    let out = run_with(
        cli_it().write_stdin("diff --git a/x b/x\n"),
        &["--diff-file", "-"],
    );
    assert_eq!(out.code, Some(0), "{}", out.stderr);
    assert!(
        out.stdout
            .contains("mode: diff from standard input (--diff-file)\n"),
        "{}",
        out.stdout
    );
}

#[test]
fn a_run_without_options_reaches_the_use_case_with_no_mode() {
    let out = run(&[]);
    assert_eq!(out.code, Some(0), "{}", out.stderr);
    assert!(out.stdout.starts_with("mode: none\n"), "{}", out.stdout);
    assert_eq!(out.stderr, "");
}

#[test]
fn named_and_set_options_reach_the_use_case() {
    let out = run(&[
        "--llm-retries",
        "5",
        "--set",
        "settings.lines.max=80",
        "--print-config",
    ]);
    assert_eq!(out.code, Some(0), "{}", out.stderr);
    assert!(
        out.stdout
            .contains("setting: --llm-retries settings.llm_retries=5\n"),
        "{}",
        out.stdout
    );
    assert!(
        out.stdout.contains("set: settings.lines.max=80\n"),
        "{}",
        out.stdout
    );
    assert!(
        out.stdout.contains("print_config: true\n"),
        "{}",
        out.stdout
    );
}

#[test]
fn a_failed_run_writes_error_and_hint_to_stderr_with_exit_two() {
    let out = run_with(cli_it().env("CLI_IT_FAIL", "1"), &[]);
    assert_eq!(out.code, Some(2));
    assert_eq!(out.stdout, "");
    assert_eq!(out.stderr, "error: canned failure\nhint: canned hint\n");
}

#[test]
fn piped_error_output_has_no_colour_codes() {
    let out = run(&["--frobnicate"]);
    assert!(!out.stderr.contains('\u{1b}'), "{:?}", out.stderr);
}

#[test]
fn colour_always_colours_piped_error_output() {
    let out = run_with(cli_it().env("CLI_IT_FAIL", "1"), &["--color", "always"]);
    assert_eq!(out.code, Some(2));
    assert!(out.stderr.contains("\u{1b}["), "{:?}", out.stderr);
}
