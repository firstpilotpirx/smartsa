use std::collections::BTreeMap;
use std::path::PathBuf;

use clap::Parser;

use super::Cli;
use crate::core::application::chosen_mode::ChosenMode;
use crate::core::application::named_setting::NamedSetting;
use crate::core::application::run_command::RunCommand;
use crate::core::domain::mode::Mode;

fn command(args: &[&str]) -> RunCommand {
    let line = std::iter::once("smartsa").chain(args.iter().copied());
    let cli = Cli::try_parse_from(line).unwrap();
    cli.to_command(PathBuf::from("/project"), BTreeMap::new())
}

fn mode(args: &[&str]) -> Option<ChosenMode> {
    command(args).mode
}

#[allow(
    clippy::unnecessary_wraps,
    reason = "compared with the optional mode of a run"
)]
fn chosen(mode: Mode, flag: &str) -> Option<ChosenMode> {
    Some(ChosenMode {
        mode,
        flag: flag.into(),
    })
}

fn setting(flag: &str, key: &str, value: &str) -> NamedSetting {
    NamedSetting {
        flag: flag.into(),
        key: key.into(),
        value: value.into(),
    }
}

#[test]
fn no_mode_option_leaves_the_mode_to_the_settings() {
    assert_eq!(mode(&[]), None);
}

#[test]
fn each_mode_option_picks_its_mode() {
    assert_eq!(
        mode(&["--uncommitted"]),
        chosen(Mode::Uncommitted, "--uncommitted")
    );
    assert_eq!(mode(&["--staged"]), chosen(Mode::Staged, "--staged"));
    assert_eq!(mode(&["--unstaged"]), chosen(Mode::Unstaged, "--unstaged"));
    assert_eq!(
        mode(&["--last-commit"]),
        chosen(Mode::LastCommit, "--last-commit")
    );
    assert_eq!(mode(&["--all"]), chosen(Mode::All, "--all"));
}

#[test]
fn a_range_holds_both_refs() {
    let range = Mode::Range {
        from: "v0.1.0".into(),
        to: "v0.2.0".into(),
    };
    assert_eq!(
        mode(&["--range", "v0.1.0..v0.2.0"]),
        chosen(range, "--range")
    );
}

#[test]
fn a_dash_diff_file_reads_standard_input() {
    assert_eq!(
        mode(&["--diff-file", "-"]),
        chosen(Mode::Stdin, "--diff-file")
    );
    let file = Mode::DiffFile {
        path: "changes.diff".into(),
    };
    assert_eq!(
        mode(&["--diff-file", "changes.diff"]),
        chosen(file, "--diff-file")
    );
}

#[test]
fn base_is_the_mode_and_the_base_setting() {
    let run = command(&["--base", "develop"]);
    let base = Mode::Base {
        base: "develop".into(),
    };
    assert_eq!(run.mode, chosen(base, "--base"));
    assert_eq!(
        run.settings,
        [setting("--base", "settings.base", "\"develop\"")]
    );
}

#[test]
fn named_options_set_their_settings_keys() {
    let cases: [(&[&str], NamedSetting); 13] = [
        (
            &["--model", "fake-model:1b"],
            setting("--model", "settings.model", "\"fake-model:1b\""),
        ),
        (
            &["--temperature", "0.2"],
            setting("--temperature", "settings.temperature", "0.2"),
        ),
        (
            &["--only-changed-lines"],
            setting(
                "--only-changed-lines",
                "settings.only_changed_lines",
                "true",
            ),
        ),
        (
            &["--llm-url", "http://localhost:9/v1"],
            setting("--llm-url", "settings.llm_url", "\"http://localhost:9/v1\""),
        ),
        (
            &["--llm-timeout", "30"],
            setting("--llm-timeout", "settings.llm_timeout_seconds", "30"),
        ),
        (
            &["--llm-retries", "5"],
            setting("--llm-retries", "settings.llm_retries", "5"),
        ),
        (
            &["-j", "4"],
            setting("--parallel", "settings.parallel", "4"),
        ),
        (
            &["--parallel", "4"],
            setting("--parallel", "settings.parallel", "4"),
        ),
        (
            &["--fail-on", "hint"],
            setting("--fail-on", "settings.fail_on", "hint"),
        ),
        (
            &["--color", "always"],
            setting("--color", "settings.color", "always"),
        ),
        (
            &["--no-color"],
            setting("--no-color", "settings.color", "never"),
        ),
        (
            &["--no-cache"],
            setting("--no-cache", "settings.cache", "false"),
        ),
        (
            &["--cache-dir", "tmp/cache"],
            setting("--cache-dir", "settings.cache_dir", "\"tmp/cache\""),
        ),
    ];
    for (args, expected) in cases {
        assert_eq!(command(args).settings, [expected], "{args:?}");
    }
}

#[test]
fn no_stats_turns_the_stats_off_in_the_flags_layer() {
    assert_eq!(
        command(&["--no-stats"]).settings,
        [setting("--no-stats", "settings.stats", "false")]
    );
}

#[test]
fn repeated_excludes_become_one_list() {
    let run = command(&["--exclude", "**/gen/**", "--exclude", "**/build/**"]);
    assert_eq!(
        run.settings,
        [setting(
            "--exclude",
            "settings.exclude_paths",
            "[\"**/gen/**\", \"**/build/**\"]"
        )]
    );
}

#[test]
fn a_quote_in_a_string_value_is_escaped() {
    let run = command(&["--model", "a\"b"]);
    assert_eq!(
        run.settings,
        [setting("--model", "settings.model", "\"a\\\"b\"")]
    );
}

#[test]
fn rule_options_set_the_rules_and_the_rule_paths() {
    let run = command(&[
        "--rule-path",
        ".smartsa/rules",
        "--rule-path",
        "team",
        "--rule",
        "N",
        "--rule",
        "P01",
    ]);
    assert_eq!(
        run.settings,
        [
            setting(
                "--rule-path",
                "settings.rule_paths",
                "[\".smartsa/rules\", \"team\"]"
            ),
            setting("--rule", "settings.rules", "[\"N\", \"P01\"]"),
        ]
    );
}

#[test]
fn set_skip_rule_and_switch_options_are_kept() {
    let run = command(&[
        "-c",
        "other.yaml",
        "--set",
        "settings.lines.max=80",
        "--skip-rule",
        "D01",
        "--print-config",
        "--dry-run",
        "--quiet",
        "--verbose",
        "--format",
        "text",
    ]);
    assert_eq!(run.config.as_deref(), Some("other.yaml"));
    assert_eq!(run.sets, ["settings.lines.max=80"]);
    assert_eq!(run.skip_rules, ["D01"]);
    assert!(run.print_config && run.dry_run && run.quiet && run.verbose);
    assert_eq!(run.settings, []);
}

#[test]
fn the_folder_and_the_environment_are_handed_on() {
    let argv = ["smartsa"];
    let cli = Cli::try_parse_from(argv).unwrap();
    let env = BTreeMap::from([("SMARTSA_BASE".to_owned(), "develop".to_owned())]);
    let run = cli.to_command(PathBuf::from("/project"), env.clone());
    assert_eq!(run.cwd, PathBuf::from("/project"));
    assert_eq!(run.env, env);
}
