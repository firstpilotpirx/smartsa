use super::entry::Entry;
use crate::core::domain::value::Value;

/// The column where `# from <origin>` starts on a short line.
const ORIGIN_COLUMN: usize = 55;
/// The fewest spaces between a long value and its origin.
const MIN_GAP: usize = 2;

/// The settings keys in the example file's order; `llm_api_key` is the line
/// of the API key, printed after `llm_api_key_env`.
const SETTINGS_ORDER: [&str; 23] = [
    "model",
    "temperature",
    "exclude_paths",
    "lines",
    "only_changed_lines",
    "llm_url",
    "llm_api_key_env",
    API_KEY,
    "llm_timeout_seconds",
    "llm_retries",
    "parallel",
    "base",
    "fail_on",
    "color",
    "cache",
    "cache_dir",
    "stats",
    "stats_dir",
    "rule_paths",
    "rules",
    "prompt_template",
    CHANGE_PROMPT_TEMPLATE,
    PAIR_PROMPT_TEMPLATE,
];

/// The rule fields in the rule file's order.
const RULE_ORDER: [&str; 12] = [
    "name",
    "severity",
    "scope",
    "lines",
    "votes",
    "quote_required",
    "callee_signatures",
    "needs_message",
    "report_unchanged_lines",
    "pair",
    "prompt",
    "language_sets",
];

const API_KEY: &str = "llm_api_key";
const SETTINGS: &str = "settings";
const PROMPT_TEMPLATE: &str = "prompt_template";
const CHANGE_PROMPT_TEMPLATE: &str = "change_prompt_template";
const PAIR_PROMPT_TEMPLATE: &str = "pair_prompt_template";
const RULES: &str = "rules";

/// Characters that make YAML read a plain scalar as something else when it
/// starts with them.
const SPECIAL_START: &[char] = &[
    '-', '?', ':', ',', '[', ']', '{', '}', '#', '&', '*', '!', '|', '>', '\'', '"', '%', '@', '`',
    ' ',
];

/// The merged view: one `<key path>: <value>  # from <origin>` line per value.
///
/// `mode:` first, then the settings in the example file's key order with the
/// `llm_api_key` line after `settings.llm_api_key_env`, then
/// `prompt_template`, `change_prompt_template` and `pair_prompt_template`,
/// then the rules in file order.
#[must_use]
pub fn print_merged(
    mode_line: &str,
    mode_origin: &str,
    entries: &[Entry],
    api_key_var: &str,
    api_key_set: bool,
) -> String {
    let mut lines = vec![line(&format!("mode: {mode_line}"), mode_origin)];
    let api_key = line(
        &format!("{API_KEY}: {}", if api_key_set { "set" } else { "not set" }),
        &format!("env {api_key_var}"),
    );
    let mut top: Vec<(usize, String)> = entries
        .iter()
        .filter_map(|entry| top_rank(entry).map(|rank| (rank, entry_line(entry))))
        .collect();
    top.push((rank_of(API_KEY), api_key));
    top.sort_by_key(|(rank, _)| *rank);
    lines.extend(top.into_iter().map(|(_, text)| text));
    lines.extend(rule_lines(entries));
    let mut text = lines.join("\n");
    text.push('\n');
    text
}

fn rank_of(key: &str) -> usize {
    SETTINGS_ORDER
        .iter()
        .position(|known| *known == key)
        .unwrap_or(SETTINGS_ORDER.len())
}

/// The place of a settings or `prompt_template` entry; `None` for a rule.
fn top_rank(entry: &Entry) -> Option<usize> {
    match entry.key.segments() {
        [first, key, ..] if first == SETTINGS => Some(rank_of(key)),
        [first, ..]
            if first == PROMPT_TEMPLATE
                || first == CHANGE_PROMPT_TEMPLATE
                || first == PAIR_PROMPT_TEMPLATE =>
        {
            Some(rank_of(first))
        }
        [first, ..] if first == RULES => None,
        _ => Some(SETTINGS_ORDER.len()),
    }
}

/// The rule lines: rules in file order, each rule's fields in the example's
/// order.
fn rule_lines(entries: &[Entry]) -> Vec<String> {
    let rules: Vec<&Entry> = entries
        .iter()
        .filter(|entry| entry.key.segments().first().is_some_and(|s| s == RULES))
        .collect();
    let mut ids: Vec<&str> = Vec::new();
    for entry in &rules {
        if let Some(id) = entry.key.segments().get(1)
            && !ids.contains(&id.as_str())
        {
            ids.push(id);
        }
    }
    let mut lines = Vec::new();
    for id in ids {
        let mut fields: Vec<(usize, &Entry)> = rules
            .iter()
            .filter(|entry| entry.key.segments().get(1).is_some_and(|s| s == id))
            .map(|entry| (field_rank(entry), *entry))
            .collect();
        fields.sort_by_key(|(rank, _)| *rank);
        lines.extend(fields.into_iter().map(|(_, entry)| entry_line(entry)));
    }
    lines
}

fn field_rank(entry: &Entry) -> usize {
    entry
        .key
        .segments()
        .get(2)
        .map_or(RULE_ORDER.len(), |field| {
            RULE_ORDER
                .iter()
                .position(|known| known == field)
                .unwrap_or(RULE_ORDER.len())
        })
}

fn entry_line(entry: &Entry) -> String {
    line(
        &format!("{}: {}", entry.key, show(&entry.value)),
        &entry.origin.to_string(),
    )
}

fn line(text: &str, origin: &str) -> String {
    let width = ORIGIN_COLUMN.max(text.chars().count() + MIN_GAP);
    format!("{text:<width$}# from {origin}")
}

fn show(value: &Value) -> String {
    match value {
        Value::Null => "null".to_owned(),
        Value::Bool(flag) => flag.to_string(),
        Value::Number(text) => text.clone(),
        Value::Str(text) if text.lines().count() > 1 => {
            format!("<{} lines>", text.lines().count())
        }
        Value::Str(text) => scalar(text.trim_end_matches('\n')),
        Value::List(items) => format!(
            "[{}]",
            items.iter().map(show).collect::<Vec<_>>().join(", ")
        ),
        Value::Map(pairs) => format!(
            "{{{}}}",
            pairs
                .iter()
                .map(|(key, item)| format!("{key}: {}", show(item)))
                .collect::<Vec<_>>()
                .join(", ")
        ),
    }
}

/// A string as a YAML scalar: plain when YAML reads it back as the same
/// text, else double-quoted.
fn scalar(text: &str) -> String {
    let misread = text.is_empty()
        || text.contains('#')
        || text.contains(": ")
        || text.ends_with(':')
        || text.starts_with(SPECIAL_START)
        || text.ends_with(' ');
    if misread {
        format!("\"{}\"", text.replace('\\', "\\\\").replace('"', "\\\""))
    } else {
        text.to_owned()
    }
}

#[cfg(test)]
#[path = "print_test.rs"]
mod print_test;
