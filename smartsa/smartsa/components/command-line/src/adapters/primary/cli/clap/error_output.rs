use std::io::{self, Write};

use owo_colors::OwoColorize;

use crate::core::application::run_failure::RunFailure;

const FLAG_PREFIX: &str = "--";

/// Writes `error: <text>` and `hint: <hint>`; with colour, `error:` is red
/// bold, `hint:` cyan and the option, key or value at fault bold.
///
/// # Errors
///
/// When the stream cannot be written.
pub fn write_error(out: &mut dyn Write, failure: &RunFailure, color: bool) -> io::Result<()> {
    if color {
        writeln!(
            out,
            "{} {}",
            "error:".red().bold(),
            bold_flags(&failure.text)
        )?;
        writeln!(out, "{} {}", "hint:".cyan(), failure.hint)?;
    } else {
        writeln!(out, "error: {}", failure.text)?;
        writeln!(out, "hint: {}", failure.hint)?;
    }
    out.flush()
}

/// Writes `warning: <text>`; with colour, `warning:` is yellow bold.
///
/// # Errors
///
/// When the stream cannot be written.
pub fn write_warning(out: &mut dyn Write, text: &str, color: bool) -> io::Result<()> {
    if color {
        writeln!(out, "{} {text}", "warning:".yellow().bold())?;
    } else {
        writeln!(out, "warning: {text}")?;
    }
    out.flush()
}

/// Writes `note: <text>`; with colour, `note:` is yellow.
///
/// # Errors
///
/// When the stream cannot be written.
pub fn write_note(out: &mut dyn Write, text: &str, color: bool) -> io::Result<()> {
    if color {
        writeln!(out, "{} {text}", "note:".yellow())?;
    } else {
        writeln!(out, "note: {text}")?;
    }
    out.flush()
}

/// The text with every option word (`--x`) in bold.
fn bold_flags(text: &str) -> String {
    text.split(' ')
        .map(|word| {
            if word.starts_with(FLAG_PREFIX) {
                word.bold().to_string()
            } else {
                word.to_owned()
            }
        })
        .collect::<Vec<_>>()
        .join(" ")
}

#[cfg(test)]
#[path = "error_output_test.rs"]
mod error_output_test;
