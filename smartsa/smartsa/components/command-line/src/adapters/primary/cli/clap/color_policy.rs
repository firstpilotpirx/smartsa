use std::collections::BTreeMap;

/// Whether an output stream is coloured, decided from the raw arguments,
/// the environment and whether that stream (stderr or stdout) is a
/// terminal — never from the settings file, which may be the broken part.
///
/// The colour option (`--color`, `--no-color`, the last one wins) beats
/// `SMARTSA_COLOR`; `auto` in either falls through to `NO_COLOR` (off),
/// `FORCE_COLOR=1` (on), `TERM=dumb` (off) and finally the terminal check.
#[must_use]
pub fn use_color(
    args: &[String],
    env: &BTreeMap<String, String>,
    is_terminal: bool,
) -> bool {
    let var = |name: &str| env.get(name).map(String::as_str);
    let chosen = option_choice(args).or_else(|| var("SMARTSA_COLOR").and_then(forced));
    if let Some(on) = chosen {
        return on;
    }
    if var("NO_COLOR").is_some_and(|value| !value.is_empty()) {
        return false;
    }
    if var("FORCE_COLOR") == Some("1") {
        return true;
    }
    if var("TERM") == Some("dumb") {
        return false;
    }
    is_terminal
}

/// The last colour option: `Some(on)` for `always`/`never`/`--no-color`,
/// `None` for `auto` or no option.
fn option_choice(args: &[String]) -> Option<bool> {
    let mut choice = None;
    let mut rest = args.iter();
    while let Some(arg) = rest.next() {
        if arg == "--no-color" {
            choice = Some(Some(false));
        } else if arg == "--color" {
            choice = rest.next().map(|value| forced(value));
        } else if let Some(value) = arg.strip_prefix("--color=") {
            choice = Some(forced(value));
        }
    }
    choice.flatten()
}

/// `always` is on, `never` is off, anything else falls through.
fn forced(value: &str) -> Option<bool> {
    match value {
        "always" => Some(true),
        "never" => Some(false),
        _ => None,
    }
}

#[cfg(test)]
#[path = "color_policy_test.rs"]
mod color_policy_test;
