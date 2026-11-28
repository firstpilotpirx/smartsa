use clap::Parser;

use super::clap_failure;
use crate::adapters::primary::cli::clap::cli::Cli;
use crate::core::application::run_failure::RunFailure;

fn failure_of(args: &[&str]) -> RunFailure {
    let line = std::iter::once("smartsa").chain(args.iter().copied());
    match Cli::try_parse_from(line) {
        Ok(_) => RunFailure {
            text: "parsed".into(),
            hint: "parsed".into(),
        },
        Err(error) => clap_failure(&error),
    }
}

#[test]
fn two_modes_name_both_and_say_to_pick_one() {
    let failure = failure_of(&["--staged", "--last-commit"]);
    assert_eq!(
        failure.text,
        "--staged and --last-commit cannot be used together"
    );
    assert_eq!(
        failure.hint,
        "pick one mode; run smartsa --help to see them"
    );
}

#[test]
fn a_mode_with_a_value_is_named_without_its_value() {
    let failure = failure_of(&["--all", "--base", "develop"]);
    assert_eq!(failure.text, "--all and --base cannot be used together");
}

#[test]
fn a_value_outside_the_list_names_it_and_lists_the_allowed_ones() {
    let failure = failure_of(&["--fail-on", "fatal"]);
    assert_eq!(failure.text, "bad value fatal for --fail-on");
    assert_eq!(failure.hint, "use one of: error, warning, hint, never");
}

#[test]
fn a_bad_colour_lists_the_colour_values() {
    let failure = failure_of(&["--color", "sometimes"]);
    assert_eq!(failure.text, "bad value sometimes for --color");
    assert_eq!(failure.hint, "use one of: auto, always, never");
}

#[test]
fn a_bad_range_says_how_a_range_is_written() {
    let failure = failure_of(&["--range", "main"]);
    assert_eq!(failure.text, "bad value main for --range");
    assert!(failure.hint.contains("<a>..<b>"), "{}", failure.hint);
}

#[test]
fn an_unknown_option_is_named_with_the_generic_hint() {
    let failure = failure_of(&["--frobnicate"]);
    assert_eq!(failure.text, "unknown option --frobnicate");
    assert_eq!(failure.hint, "run smartsa --help to see every option");
}

#[test]
fn other_errors_keep_clap_s_first_line_without_its_prefix() {
    let failure = failure_of(&["--model"]);
    assert!(!failure.text.is_empty(), "{failure:?}");
    assert!(!failure.text.starts_with("error:"), "{}", failure.text);
    assert!(!failure.text.contains('\n'), "{}", failure.text);
    assert_eq!(failure.hint, "run smartsa --help to see every option");
}
