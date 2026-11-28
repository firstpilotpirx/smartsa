//! Compiles a rule's regexes and path globs, naming the key at fault.

use globset::{GlobBuilder, GlobSet, GlobSetBuilder};
use regex::Regex;

use super::pattern_error::PatternError;

/// Compiles `text` as a regex that searches anywhere.
///
/// # Errors
///
/// A [`PatternError`] with `rule`, `key` and the compiler's reason.
pub fn compile_regex(text: &str, rule: &str, key: &str) -> Result<Regex, PatternError> {
    Regex::new(text).map_err(|error| pattern_error(rule, key, &error.to_string()))
}

/// Compiles `globs` into one set where `*` stays in one folder and `**`
/// crosses folders.
///
/// # Errors
///
/// A [`PatternError`] with `rule`, `key[i]` of the first bad glob and the
/// compiler's reason.
pub fn compile_globs(globs: &[String], rule: &str, key: &str) -> Result<GlobSet, PatternError> {
    let mut builder = GlobSetBuilder::new();
    for (position, text) in globs.iter().enumerate() {
        let glob = GlobBuilder::new(text)
            .literal_separator(true)
            .build()
            .map_err(|error| {
                pattern_error(rule, &format!("{key}[{position}]"), &error.to_string())
            })?;
        builder.add(glob);
    }
    builder
        .build()
        .map_err(|error| pattern_error(rule, key, &error.to_string()))
}

/// The error with the compiler's last non-empty line as its reason: a regex
/// error spans several lines with the pattern and a caret above the reason.
fn pattern_error(rule: &str, key: &str, message: &str) -> PatternError {
    let reason = message
        .lines()
        .map(str::trim)
        .rfind(|line| !line.is_empty())
        .unwrap_or_default();
    PatternError {
        rule: rule.to_owned(),
        key: key.to_owned(),
        detail: reason.trim_start_matches("error: ").to_owned(),
    }
}

#[cfg(test)]
#[path = "pattern_test.rs"]
mod pattern_test;
