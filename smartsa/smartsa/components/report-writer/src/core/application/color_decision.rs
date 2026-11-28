//! Whether the report is coloured.

use std::collections::BTreeMap;

use crate::core::domain::color_choice::ColorChoice;

/// Whether the report on stdout is coloured, in the order of the error
/// output's colour rule: `Always` and `Never` win; `Auto` falls through to
/// `NO_COLOR` (non-empty: off), `FORCE_COLOR=1` (on), `TERM=dumb` (off) and
/// finally whether stdout is a terminal.
#[must_use]
pub fn use_color(
    choice: ColorChoice,
    env: &BTreeMap<String, String>,
    stdout_is_terminal: bool,
) -> bool {
    let var = |name: &str| env.get(name).map(String::as_str);
    match choice {
        ColorChoice::Always => true,
        ColorChoice::Never => false,
        ColorChoice::Auto => {
            if var("NO_COLOR").is_some_and(|value| !value.is_empty()) {
                false
            } else if var("FORCE_COLOR") == Some("1") {
                true
            } else if var("TERM") == Some("dumb") {
                false
            } else {
                stdout_is_terminal
            }
        }
    }
}

#[cfg(test)]
#[path = "color_decision_test.rs"]
mod color_decision_test;
