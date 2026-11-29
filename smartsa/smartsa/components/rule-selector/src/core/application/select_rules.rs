use crate::core::domain::compiled_rule::CompiledRule;
use crate::core::domain::line_limit::LineLimit;
use crate::core::domain::pair::Pair;
use crate::core::domain::piece::Piece;

/// Pairs each piece with every given rule that fits it.
#[derive(Debug, Clone)]
pub struct SelectRules {
    rules: Vec<CompiledRule>,
    shared: LineLimit,
}

impl SelectRules {
    /// `rules` are the turned-on rules in their order; `shared` is
    /// `settings.lines`.
    #[must_use]
    pub fn new(rules: Vec<CompiledRule>, shared: LineLimit) -> Self {
        Self { rules, shared }
    }

    /// The pairs in piece order, then in rule order.
    #[must_use]
    pub fn select(&self, pieces: &[Piece]) -> Vec<Pair> {
        pieces
            .iter()
            .enumerate()
            .flat_map(|(index, piece)| {
                self.rules
                    .iter()
                    .filter(|rule| rule.fits(piece, self.shared))
                    .map(move |rule| Pair {
                        piece: index,
                        rule_id: rule.id.clone(),
                        rule_name: rule.name.clone(),
                        votes: rule.votes,
                    })
            })
            .collect()
    }
}

#[cfg(test)]
#[path = "select_rules_test.rs"]
mod select_rules_test;
