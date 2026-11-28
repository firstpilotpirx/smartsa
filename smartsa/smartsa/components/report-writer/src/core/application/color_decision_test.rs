use std::collections::BTreeMap;

use super::use_color;
use crate::core::domain::color_choice::ColorChoice;

fn env(pairs: &[(&str, &str)]) -> BTreeMap<String, String> {
    pairs
        .iter()
        .map(|(k, v)| ((*k).to_owned(), (*v).to_owned()))
        .collect()
}

#[test]
fn auto_follows_the_terminal() {
    assert!(use_color(ColorChoice::Auto, &env(&[]), true));
    assert!(!use_color(ColorChoice::Auto, &env(&[]), false));
}

#[test]
fn the_no_colour_variable_wins_over_a_terminal() {
    assert!(!use_color(
        ColorChoice::Auto,
        &env(&[("NO_COLOR", "1")]),
        true
    ));
}

#[test]
fn an_empty_no_colour_variable_is_ignored() {
    assert!(use_color(
        ColorChoice::Auto,
        &env(&[("NO_COLOR", "")]),
        true
    ));
}

#[test]
fn a_dumb_terminal_gets_no_colour() {
    assert!(!use_color(
        ColorChoice::Auto,
        &env(&[("TERM", "dumb")]),
        true
    ));
}

#[test]
fn force_colour_turns_colour_on_off_a_terminal() {
    assert!(use_color(
        ColorChoice::Auto,
        &env(&[("FORCE_COLOR", "1")]),
        false
    ));
}

#[test]
fn colour_can_be_forced() {
    assert!(use_color(ColorChoice::Always, &env(&[]), false));
    assert!(use_color(
        ColorChoice::Always,
        &env(&[("NO_COLOR", "1")]),
        false
    ));
}

#[test]
fn never_turns_colour_off_on_a_terminal() {
    assert!(!use_color(
        ColorChoice::Never,
        &env(&[("FORCE_COLOR", "1")]),
        true
    ));
}
