use crate::core::domain::check_item::CheckItem;
use crate::core::domain::pair::Pair;
use crate::core::domain::pairing::Pairing;
use crate::core::domain::piece::Piece;
use crate::core::domain::rule_filter::RuleFilter;

/// One check item per pair, in pair order: the pair's piece, its rule, the
/// examples of the rule's language set that holds the piece's language and
/// the pair piece of a two-file rule. A pair whose piece or rule is unknown,
/// or whose two-file rule found no pair piece, is left out.
#[must_use]
pub fn check_items(pieces: &[Piece], pairs: &[Pair], rules: &[RuleFilter]) -> Vec<CheckItem> {
    pairs
        .iter()
        .filter(|pair| pair.is_checked())
        .filter_map(|pair| {
            let piece = pieces.get(pair.piece)?;
            let rule = rules.iter().find(|rule| rule.id == pair.rule_id)?;
            let examples = rule
                .language_sets
                .iter()
                .find(|set| set.languages.contains(&piece.language))
                .map(|set| set.examples.clone())
                .unwrap_or_default();
            Some(CheckItem {
                piece: piece.clone(),
                rule: rule.clone(),
                examples,
                pair: match &pair.pairing {
                    Some(Pairing::Found(found)) => Some((**found).clone()),
                    _ => None,
                },
                short: pair.short && piece.short.is_some(),
            })
        })
        .collect()
}

/// The verbose note of each pair whose two-file rule found no pair piece, in
/// pair order: `<rule id> skipped <path>:<line> <name>: <why>`; the note
/// writer adds the `note:` prefix.
#[must_use]
pub fn skip_notes(pieces: &[Piece], pairs: &[Pair]) -> Vec<String> {
    pairs
        .iter()
        .filter_map(|pair| {
            let Some(Pairing::Missing(why)) = pair.pairing else {
                return None;
            };
            let piece = pieces.get(pair.piece)?;
            Some(format!(
                "{} skipped {}:{} {}: {}",
                pair.rule_id,
                piece.path,
                piece.first_line,
                piece.name,
                why.text()
            ))
        })
        .collect()
}

#[cfg(test)]
#[path = "check_items_test.rs"]
mod check_items_test;
