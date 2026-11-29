//! The prompt for one pair, built from the shared prompt template, the
//! change prompt template or the pair prompt template.

use super::json_text::json_string;
use crate::core::domain::check_pair::CheckPair;
use crate::core::domain::example::{Example, Verdict};
use crate::core::domain::piece_input::PieceInput;
use crate::core::domain::prompt::Prompt;
use crate::core::domain::rule_input::RuleInput;

/// The placeholders the template may name; any other braces stay as they are.
const PLACEHOLDERS: [&str; 20] = [
    "{name}",
    "{question}",
    "{violation_if}",
    "{not_violation}",
    "{examples}",
    "{language}",
    "{code}",
    "{path}",
    "{package}",
    "{class}",
    "{function}",
    "{signature}",
    "{scope}",
    "{lines}",
    "{changed_lines}",
    "{pair_path}",
    "{pair_lines}",
    "{pair_function}",
    "{pair_signature}",
    "{pair_code}",
];

/// The placeholders only the change prompt template may name, besides the
/// shared ones.
const CHANGE_PLACEHOLDERS: [&str; 3] = ["{before}", "{after}", "{message}"];

/// Fills the known placeholders of the prompt template, of the change prompt
/// template for a change piece, or of the pair prompt template for a pair
/// with a pair piece.
#[derive(Debug, Clone)]
pub struct PromptBuilder {
    template: String,
    /// The template of a change piece.
    change_template: String,
    /// The template of a pair with a pair piece.
    pair_template: String,
}

impl PromptBuilder {
    /// A builder whose change and pair templates are the shared template
    /// until [`Self::with_change`] and [`Self::with_pair_template`] set
    /// their own.
    #[must_use]
    pub fn new(template: &str) -> Self {
        Self {
            template: template.to_owned(),
            change_template: template.to_owned(),
            pair_template: template.to_owned(),
        }
    }

    /// The same builder with `change_template` for change pieces.
    #[must_use]
    pub fn with_change(mut self, change_template: &str) -> Self {
        change_template.clone_into(&mut self.change_template);
        self
    }

    /// The same builder with `pair_template` for a pair with a pair piece.
    #[must_use]
    pub fn with_pair_template(self, pair_template: &str) -> Self {
        Self {
            pair_template: pair_template.to_owned(),
            ..self
        }
    }

    /// The prompt of `pair`: from the pair template when it has a pair
    /// piece, else as [`Self::build`] builds it.
    #[must_use]
    pub fn build_pair(&self, pair: &CheckPair) -> Prompt {
        let Some(other) = pair.pair.as_ref() else {
            return self.build(&pair.piece, &pair.rule);
        };
        fill(
            &self.pair_template,
            pair.piece.text.len() + other.text.len(),
            find_shared,
            |name| value(name, &pair.piece, Some(other), &pair.rule),
        )
    }

    /// The prompt for `piece` checked against `rule`, in one pass over the
    /// template: a filled value is never searched for placeholders again.
    /// A piece with code before the change (a change or class change piece)
    /// is built from the change template.
    #[must_use]
    pub fn build(&self, piece: &PieceInput, rule: &RuleInput) -> Prompt {
        if piece.before.is_some() {
            return self.build_change(piece, rule);
        }
        fill(&self.template, piece.text.len(), find_shared, |name| {
            value(name, piece, None, rule)
        })
    }

    /// The prompt of a change piece from the change template: the shared
    /// placeholders and the code before, the code after and the message.
    fn build_change(&self, piece: &PieceInput, rule: &RuleInput) -> Prompt {
        fill(
            &self.change_template,
            2 * piece.text.len(),
            |tail| {
                CHANGE_PLACEHOLDERS
                    .into_iter()
                    .chain(PLACEHOLDERS)
                    .find(|name| tail.starts_with(name))
            },
            |name| change_value(name, piece, rule),
        )
    }
}

/// `template` with each placeholder that `find` names at the start of the
/// rest replaced by its `value`, in one pass; `extra` is the room reserved
/// beyond the template's length.
fn fill(
    template: &str,
    extra: usize,
    find: impl Fn(&str) -> Option<&'static str>,
    value: impl Fn(&str) -> String,
) -> Prompt {
    let mut out = String::with_capacity(template.len() + extra);
    let mut rest = template;
    while let Some(start) = rest.find('{') {
        out.push_str(&rest[..start]);
        let tail = &rest[start..];
        if let Some(name) = find(tail) {
            out.push_str(&value(name));
            rest = &tail[name.len()..];
        } else {
            out.push('{');
            rest = &tail[1..];
        }
    }
    out.push_str(rest);
    Prompt::new(out)
}

/// The shared placeholder at the start of `tail`, if any.
fn find_shared(tail: &str) -> Option<&'static str> {
    PLACEHOLDERS.into_iter().find(|name| tail.starts_with(name))
}

fn change_value(placeholder: &str, piece: &PieceInput, rule: &RuleInput) -> String {
    match placeholder {
        "{before}" => before(piece),
        "{after}" => code(piece),
        "{message}" => piece.message.clone().unwrap_or_default(),
        _ => value(placeholder, piece, None, rule),
    }
}

/// The piece's code before the change, each line with its old file line
/// number, written as [`code`] writes the code after it.
fn before(piece: &PieceInput) -> String {
    let text = piece.before.as_deref().unwrap_or_default();
    if let Some(map) = &piece.before_line_numbers {
        return mapped(text, map, |_| false);
    }
    let first = piece.before_first_line.max(1);
    let last = first.saturating_add(count(text.lines().count()).saturating_sub(1));
    numbered(text, first, last, |_| false)
}

fn value(
    placeholder: &str,
    piece: &PieceInput,
    pair: Option<&PieceInput>,
    rule: &RuleInput,
) -> String {
    if let Some(field) = placeholder.strip_prefix("{pair_") {
        return pair.map_or_else(String::new, |pair| piece_value(&format!("{{{field}"), pair));
    }
    match placeholder {
        "{name}" => rule.name.clone(),
        "{question}" => rule.question.clone(),
        "{violation_if}" => list(&rule.violation_if),
        "{not_violation}" => list(&rule.not_violation),
        "{examples}" => examples(&rule.examples),
        _ => piece_value(placeholder, piece),
    }
}

/// The value of a piece placeholder (`{path}`, `{code}` ...) for `piece`.
fn piece_value(placeholder: &str, piece: &PieceInput) -> String {
    match placeholder {
        "{language}" => piece.language.clone(),
        "{path}" => piece.path.clone(),
        "{package}" => piece.package.clone(),
        "{class}" => piece.class.clone(),
        "{function}" => piece.function.clone(),
        "{signature}" => piece.signature.clone(),
        "{scope}" => piece.scope.clone(),
        "{lines}" => format!("{}-{}", piece.first_line, piece.last_line),
        "{changed_lines}" => runs(&piece.changed_lines),
        _ => code(piece),
    }
}

/// The changed lines as runs of adjacent lines, such as `42-44, 50`.
fn runs(lines: &[u32]) -> String {
    let mut sorted = lines.to_vec();
    sorted.sort_unstable();
    sorted.dedup();
    let mut runs: Vec<(u32, u32)> = Vec::new();
    for line in sorted {
        match runs.last_mut() {
            Some((_, last)) if last.saturating_add(1) == line => *last = line,
            _ => runs.push((line, line)),
        }
    }
    runs.iter()
        .map(|&(first, last)| {
            if first == last {
                first.to_string()
            } else {
                format!("{first}-{last}")
            }
        })
        .collect::<Vec<_>>()
        .join(", ")
}

/// The piece's code, each line with its change mark and file line number:
/// from the line map when the piece has one, else counted from its first line.
fn code(piece: &PieceInput) -> String {
    let changed = |line| piece.changed_lines.contains(&line);
    if let Some(map) = &piece.line_numbers {
        return mapped(&piece.text, map, changed);
    }
    let last = piece.last_line.max(piece.first_line);
    numbered(&piece.text, piece.first_line, last, changed)
}

/// `text` with each line prefixed by a mark (`>` when `changed`, else a
/// space), a space, its number right-aligned to the digits of `last` and ` | `.
fn numbered(text: &str, first: u32, last: u32, changed: impl Fn(u32) -> bool) -> String {
    prefixed(text, first.., last.to_string().len(), changed)
}

/// `text` numbered as [`numbered`] numbers it, each line taking its number
/// from `map`, right-aligned to the widest one.
fn mapped(text: &str, map: &[u32], changed: impl Fn(u32) -> bool) -> String {
    let width = map
        .iter()
        .max()
        .map_or(1, |widest| widest.to_string().len());
    prefixed(text, map.iter().copied(), width, changed)
}

fn prefixed(
    text: &str,
    numbers: impl Iterator<Item = u32>,
    width: usize,
    changed: impl Fn(u32) -> bool,
) -> String {
    text.lines()
        .zip(numbers)
        .map(|(line, number)| {
            let mark = if changed(number) { '>' } else { ' ' };
            format!("{mark} {number:>width$} | {line}")
        })
        .collect::<Vec<_>>()
        .join("\n")
}

fn count(n: usize) -> u32 {
    u32::try_from(n).unwrap_or(u32::MAX)
}

fn list(items: &[String]) -> String {
    items
        .iter()
        .map(|item| format!("- {item}"))
        .collect::<Vec<_>>()
        .join("\n")
}

fn examples(examples: &[Example]) -> String {
    examples
        .iter()
        .map(example)
        .collect::<Vec<_>>()
        .join("\n\n")
}

fn example(example: &Example) -> String {
    let verdict = match example.verdict {
        Verdict::Violation => "violation",
        Verdict::Ok => "ok",
    };
    format!(
        "Example ({verdict}):\n{}\nAnswer: {}",
        numbered(
            &example.code,
            1,
            count(example.code.lines().count()).max(1),
            |_| false
        ),
        sample_answer(example)
    )
}

/// The answer the model should give for `example`, in the answer format: a
/// violation's reason comes before its verdict.
#[must_use]
pub fn sample_answer(example: &Example) -> String {
    match example.verdict {
        Verdict::Ok => "{\"violation\": false}".to_owned(),
        Verdict::Violation => {
            let quote = example.quote.as_deref().unwrap_or_default();
            let reason = example.reason.as_deref().unwrap_or_default();
            format!(
                "{{\"reason\": {}, \"violation\": true, \"line\": {}, \"quote\": {}}}",
                json_string(reason),
                quote_line(&example.code, quote),
                json_string(quote)
            )
        }
    }
}

/// The 1-based line of `code` where `quote` starts; 1 when it is not there.
fn quote_line(code: &str, quote: &str) -> usize {
    let quote = quote.trim();
    if quote.is_empty() {
        return 1;
    }
    code.find(quote)
        .map_or(1, |at| code[..at].matches('\n').count() + 1)
}

#[cfg(test)]
#[path = "prompt_builder_test.rs"]
mod prompt_builder_test;
