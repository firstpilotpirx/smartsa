use crate::core::domain::check_item::CheckItem;
use crate::core::domain::pair::Pair;
use crate::core::domain::piece::Piece;
use crate::core::domain::rule_filter::RuleFilter;

/// One check item per pair, in pair order: the pair's piece, its rule and the
/// examples of the rule's language set that holds the piece's language. A
/// pair whose piece or rule is unknown is left out.
#[must_use]
pub fn check_items(pieces: &[Piece], pairs: &[Pair], rules: &[RuleFilter]) -> Vec<CheckItem> {
    pairs
        .iter()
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
            })
        })
        .collect()
}

#[cfg(test)]
#[path = "check_items_test.rs"]
mod check_items_test;
