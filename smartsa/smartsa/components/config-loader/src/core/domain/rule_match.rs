//! Rule ids and how the entries of the rules setting and of `--skip-rule`
//! select them.

/// An entry that selects no available rule, by the list it came from.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum NoMatch {
    /// An entry of the rules setting.
    On(String),
    /// A `--skip-rule` entry.
    Skip(String),
}

/// Whether `id` is one or more capital letters followed by two or more
/// digits.
#[must_use]
pub fn is_rule_id(id: &str) -> bool {
    let letters = id.chars().take_while(char::is_ascii_uppercase).count();
    let digits = &id[letters..];
    letters >= 1 && digits.len() >= 2 && digits.chars().all(|c| c.is_ascii_digit())
}

/// The available ids some `on` entry selects and no `skip` entry selects, in
/// available order. An entry equal to an available id selects that id; any
/// other entry selects every id that starts with it.
///
/// # Errors
///
/// The first entry of `on`, then of `skip`, that selects no available id.
pub fn turned_on(
    available: &[String],
    on: &[String],
    skip: &[String],
) -> Result<Vec<String>, NoMatch> {
    if let Some(entry) = on.iter().find(|entry| !selects_any(available, entry)) {
        return Err(NoMatch::On(entry.clone()));
    }
    if let Some(entry) = skip.iter().find(|entry| !selects_any(available, entry)) {
        return Err(NoMatch::Skip(entry.clone()));
    }
    Ok(available
        .iter()
        .filter(|id| selected(available, on, id) && !selected(available, skip, id))
        .cloned()
        .collect())
}

/// Whether some entry of `entries` selects `id`.
fn selected(available: &[String], entries: &[String], id: &str) -> bool {
    entries.iter().any(|entry| selects(available, entry, id))
}

fn selects_any(available: &[String], entry: &str) -> bool {
    available.iter().any(|id| selects(available, entry, id))
}

/// An entry equal to an available id selects only that id; any other entry
/// is a prefix.
fn selects(available: &[String], entry: &str, id: &str) -> bool {
    if available.iter().any(|known| known == entry) {
        id == entry
    } else {
        id.starts_with(entry)
    }
}

#[cfg(test)]
#[path = "rule_match_test.rs"]
mod rule_match_test;
