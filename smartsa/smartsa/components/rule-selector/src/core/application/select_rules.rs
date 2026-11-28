use crate::core::domain::compiled_rule::CompiledRule;
use crate::core::domain::line_limit::LineLimit;
use crate::core::domain::pair::Pair;
use crate::core::domain::piece::Piece;

/// Pairs each piece with every chosen rule that fits it.
#[derive(Debug, Clone)]
pub struct SelectRules {
    rules: Vec<CompiledRule>,
    shared: LineLimit,
    only: Vec<String>,
    skip: Vec<String>,
}

impl SelectRules {
    /// `rules` in file order; `shared` is `settings.lines`; `only` (empty:
    /// every rule) and `skip` are the rule ids of `--rule` and `--skip-rule`.
    #[must_use]
    pub fn new(
        rules: Vec<CompiledRule>,
        shared: LineLimit,
        only: Vec<String>,
        skip: Vec<String>,
    ) -> Self {
        Self {
            rules,
            shared,
            only,
            skip,
        }
    }

    /// The pairs in piece order, then in rule order.
    #[must_use]
    pub fn select(&self, pieces: &[Piece]) -> Vec<Pair> {
        let chosen: Vec<&CompiledRule> = self.rules.iter().filter(|r| self.chosen(r)).collect();
        pieces
            .iter()
            .enumerate()
            .flat_map(|(index, piece)| {
                chosen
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

    /// Whether the run's `--rule` and `--skip-rule` keep `rule`.
    fn chosen(&self, rule: &CompiledRule) -> bool {
        (self.only.is_empty() || self.only.contains(&rule.id)) && !self.skip.contains(&rule.id)
    }
}

#[cfg(test)]
#[path = "select_rules_test.rs"]
mod select_rules_test;
