//! Turns a read answer into a finding that holds up: the file line, the
//! quote check and the changed-line check.

use crate::core::domain::answer::Answer;
use crate::core::domain::check_pair::CheckPair;
use crate::core::domain::finding::{Finding, PairPlace};
use crate::core::domain::piece_input::PieceInput;

/// A place inside the piece: 1-based line and 1-based column in chars.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Spot {
    line: u32,
    column: u32,
}

/// The finding an answer gives for a pair, or `None` when the answer reports
/// no violation or the violation does not hold up.
///
/// For a two-file pair the quote is looked for in the piece the answer names,
/// then in the other; the changed-line check applies only to the main piece.
#[must_use]
pub fn verify(answer: &Answer, pair: &CheckPair, only_changed_lines: bool) -> Option<Finding> {
    if !answer.violation {
        return None;
    }
    let quote = answer.quote.as_deref().map(strip_number_prefixes);
    let quote = quote.as_deref().map_or("", str::trim);
    let main = &pair.piece;
    let pieces: Vec<(&PieceInput, Option<&PieceInput>)> = match &pair.pair {
        Some(second) if answer.piece == Some(2) => vec![(second, Some(main)), (main, Some(second))],
        Some(second) => vec![(main, Some(second)), (second, Some(main))],
        None => vec![(main, None)],
    };
    let (piece, other, spot) = if pair.rule.quote_required {
        pieces.into_iter().find_map(|(piece, other)| {
            quote_spot(&piece.text, quote, piece_line(piece, answer.line))
                .map(|spot| (piece, other, spot))
        })?
    } else {
        let (piece, other) = pieces[0];
        let line = piece_line(piece, answer.line).unwrap_or(1);
        let column = if quote.is_empty() {
            1
        } else {
            starts(&piece.text, quote)
                .find(|spot| spot.line == line)
                .map_or(1, |spot| spot.column)
        };
        (piece, other, Spot { line, column })
    };
    let line = piece.first_line.saturating_add(spot.line - 1);
    let in_main = std::ptr::eq(piece, main);
    if only_changed_lines && in_main && !piece.changed_lines.contains(&line) {
        return None;
    }
    Some(Finding {
        rule_id: pair.rule.id.clone(),
        rule_name: pair.rule.name.clone(),
        severity: pair.rule.severity,
        path: piece.path.clone(),
        line,
        column: spot.column,
        place: piece.place.clone(),
        quote: quote.to_owned(),
        reason: answer.reason.clone().unwrap_or_default(),
        pair: other.map(|other| PairPlace {
            path: other.path.clone(),
            line: other.first_line,
            name: other.function.clone(),
        }),
    })
}

/// Where the quote starts: on the model's line when an occurrence starts
/// there, else the first occurrence; `None` when the quote is empty or absent.
fn quote_spot(text: &str, quote: &str, model_line: Option<u32>) -> Option<Spot> {
    if quote.is_empty() {
        return None;
    }
    let mut first = None;
    for spot in starts(text, quote) {
        if Some(spot.line) == model_line {
            return Some(spot);
        }
        first.get_or_insert(spot);
    }
    first
}

/// Every place in `text` where `quote` starts.
fn starts<'a>(text: &'a str, quote: &'a str) -> impl Iterator<Item = Spot> + 'a {
    text.match_indices(quote)
        .map(|(offset, _)| spot_at(text, offset))
}

fn spot_at(text: &str, offset: usize) -> Spot {
    let before = &text[..offset];
    let line_start = before.rfind('\n').map_or(0, |at| at + 1);
    Spot {
        line: count(before.matches('\n').count()).saturating_add(1),
        column: count(before[line_start..].chars().count()).saturating_add(1),
    }
}

/// The quote with the line-number prefix (`> 43 | `, `  42 | `) the model may
/// have copied from the code taken off each of its lines.
fn strip_number_prefixes(quote: &str) -> String {
    quote
        .split('\n')
        .map(strip_number_prefix)
        .collect::<Vec<_>>()
        .join("\n")
}

/// One line without a leading `[> ]* <digits> | `; the line as it is when it
/// has no such prefix.
fn strip_number_prefix(line: &str) -> &str {
    let rest = line.trim_start_matches(['>', ' ']);
    let digits = rest.len() - rest.trim_start_matches(|c: char| c.is_ascii_digit()).len();
    if digits == 0 {
        return line;
    }
    match rest[digits..].trim_start_matches(' ').strip_prefix('|') {
        Some(code) => code.strip_prefix(' ').unwrap_or(code),
        None => line,
    }
}

/// The piece line of the model's file line; `None` when the model named no
/// line or a line outside the piece.
fn piece_line(piece: &PieceInput, file_line: Option<u32>) -> Option<u32> {
    file_line
        .filter(|line| (piece.first_line..=piece.last_line).contains(line))
        .map(|line| line - piece.first_line + 1)
}

fn count(n: usize) -> u32 {
    u32::try_from(n).unwrap_or(u32::MAX)
}

#[cfg(test)]
#[path = "verify_test.rs"]
mod verify_test;
