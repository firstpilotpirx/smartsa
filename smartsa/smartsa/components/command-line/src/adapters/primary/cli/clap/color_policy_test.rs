use std::collections::BTreeMap;

use super::use_color;

fn args(list: &[&str]) -> Vec<String> {
    list.iter().map(|arg| (*arg).to_owned()).collect()
}

fn env(pairs: &[(&str, &str)]) -> BTreeMap<String, String> {
    pairs
        .iter()
        .map(|(key, value)| ((*key).to_owned(), (*value).to_owned()))
        .collect()
}

#[test]
fn a_terminal_gets_colour() {
    assert!(use_color(&args(&[]), &env(&[]), true));
}

#[test]
fn a_pipe_gets_no_colour() {
    assert!(!use_color(&args(&[]), &env(&[]), false));
}

#[test]
fn always_forces_colour_on_a_pipe() {
    assert!(use_color(&args(&["--color", "always"]), &env(&[]), false));
    assert!(use_color(&args(&["--color=always"]), &env(&[]), false));
}

#[test]
fn never_and_no_color_turn_colour_off_on_a_terminal() {
    assert!(!use_color(&args(&["--color", "never"]), &env(&[]), true));
    assert!(!use_color(&args(&["--no-color"]), &env(&[]), true));
}

#[test]
fn the_last_colour_option_wins() {
    assert!(use_color(
        &args(&["--no-color", "--color", "always"]),
        &env(&[]),
        false
    ));
    assert!(!use_color(
        &args(&["--color", "always", "--no-color"]),
        &env(&[]),
        true
    ));
}

#[test]
fn the_option_beats_the_environment() {
    let environment = env(&[("SMARTSA_COLOR", "never"), ("NO_COLOR", "1")]);
    assert!(use_color(
        &args(&["--color", "always"]),
        &environment,
        false
    ));
}

#[test]
fn smartsa_color_beats_no_color() {
    let environment = env(&[("SMARTSA_COLOR", "always"), ("NO_COLOR", "1")]);
    assert!(use_color(&args(&[]), &environment, false));
    assert!(!use_color(
        &args(&[]),
        &env(&[("SMARTSA_COLOR", "never")]),
        true
    ));
}

#[test]
fn no_color_turns_colour_off_unless_empty() {
    assert!(!use_color(&args(&[]), &env(&[("NO_COLOR", "1")]), true));
    assert!(use_color(&args(&[]), &env(&[("NO_COLOR", "")]), true));
}

#[test]
fn force_color_turns_colour_on_a_pipe() {
    assert!(use_color(&args(&[]), &env(&[("FORCE_COLOR", "1")]), false));
}

#[test]
fn a_dumb_terminal_gets_no_colour() {
    assert!(!use_color(&args(&[]), &env(&[("TERM", "dumb")]), true));
}

#[test]
fn auto_falls_through_to_the_terminal_check() {
    assert!(!use_color(&args(&["--color", "auto"]), &env(&[]), false));
    assert!(use_color(
        &args(&[]),
        &env(&[("SMARTSA_COLOR", "auto")]),
        true
    ));
}
