use std::error::Error as _;

use clap::error::{ContextKind, ContextValue, ErrorKind};

use crate::core::application::run_failure::RunFailure;

const CONFLICT_HINT: &str = "pick one mode; run smartsa --help to see them";
const GENERIC_HINT: &str = "run smartsa --help to see every option";
const ERROR_PREFIX: &str = "error: ";

/// A clap error as our own error and hint lines.
///
/// - a conflict: `<a> and <b> cannot be used together`, hint to pick one mode;
/// - a value outside the possible values: `bad value <v> for <--flag>`,
///   hint `use one of: <values>`;
/// - a value a value parser refused: `bad value <v> for <--flag>`, hint the
///   parser's own message;
/// - an unknown argument: `unknown option <arg>`, hint to see the help;
/// - anything else: clap's first message line, hint to see the help.
#[must_use]
pub fn clap_failure(error: &clap::Error) -> RunFailure {
    let arg = context(error, ContextKind::InvalidArg).map(|arg| flag_name(&arg));
    let value = context(error, ContextKind::InvalidValue).filter(|value| !value.is_empty());
    match (error.kind(), arg, value) {
        (ErrorKind::ArgumentConflict, Some(arg), _) => {
            let prior = context(error, ContextKind::PriorArg)
                .map(|prior| flag_name(&prior))
                .unwrap_or_default();
            failure(
                format!("{arg} and {prior} cannot be used together"),
                CONFLICT_HINT,
            )
        }
        (ErrorKind::InvalidValue, Some(arg), Some(value)) => {
            let allowed = context(error, ContextKind::ValidValue).unwrap_or_default();
            failure(
                format!("bad value {value} for {arg}"),
                &format!("use one of: {allowed}"),
            )
        }
        (ErrorKind::ValueValidation, Some(arg), Some(value)) => {
            let reason = error
                .source()
                .map_or_else(|| GENERIC_HINT.to_owned(), ToString::to_string);
            failure(format!("bad value {value} for {arg}"), &reason)
        }
        (ErrorKind::UnknownArgument, Some(arg), _) => {
            failure(format!("unknown option {arg}"), GENERIC_HINT)
        }
        _ => failure(first_line(error), GENERIC_HINT),
    }
}

fn failure(text: String, hint: &str) -> RunFailure {
    RunFailure {
        text,
        hint: hint.to_owned(),
    }
}

/// One context value of the error as text; a list is joined with `, `.
fn context(error: &clap::Error, kind: ContextKind) -> Option<String> {
    match error.get(kind)? {
        ContextValue::String(text) => Some(text.clone()),
        ContextValue::Strings(texts) => Some(texts.join(", ")),
        other => Some(other.to_string()),
    }
}

/// `--base <REF>` → `--base`.
fn flag_name(arg: &str) -> String {
    arg.split_whitespace().next().unwrap_or(arg).to_owned()
}

fn first_line(error: &clap::Error) -> String {
    let rendered = error.to_string();
    let line = rendered.lines().next().unwrap_or_default();
    line.strip_prefix(ERROR_PREFIX).unwrap_or(line).to_owned()
}

#[cfg(test)]
#[path = "clap_failure_test.rs"]
mod clap_failure_test;
