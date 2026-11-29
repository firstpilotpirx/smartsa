use crate::core::domain::compiled_rule::CompiledRule;
use crate::core::domain::decision::Decision;
use crate::core::domain::detector_result::DetectorResult;
use crate::core::domain::line_limit::LineLimit;
use crate::core::domain::pair::Pair;
use crate::core::domain::piece::Piece;
use crate::core::domain::piece_form::PieceForm;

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

    /// The pairs in piece order, then in rule order: the decisions whose
    /// result is `Asked`.
    #[must_use]
    pub fn select(&self, pieces: &[Piece]) -> Vec<Pair> {
        self.decide(pieces)
            .filter(|(_, _, (result, _))| *result == DetectorResult::Asked)
            .map(|(piece, rule, (_, form))| Pair {
                piece,
                rule_id: rule.id.clone(),
                rule_name: rule.name.clone(),
                votes: rule.votes,
                short: form == PieceForm::Short,
            })
            .collect()
    }

    /// The detector result of every piece and rule that applies to it, in
    /// piece order, then in rule order.
    #[must_use]
    pub fn explain(&self, pieces: &[Piece]) -> Vec<Decision> {
        self.decide(pieces)
            .map(|(piece, rule, (result, _))| Decision {
                piece,
                rule_id: rule.id.clone(),
                result,
            })
            .collect()
    }

    /// The one check both `select` and `explain` are built on.
    fn decide<'a>(
        &'a self,
        pieces: &'a [Piece],
    ) -> impl Iterator<Item = (usize, &'a CompiledRule, (DetectorResult, PieceForm))> + 'a {
        pieces.iter().enumerate().flat_map(move |(index, piece)| {
            self.rules.iter().filter_map(move |rule| {
                rule.detect_form(piece, self.shared)
                    .map(|result| (index, rule, result))
            })
        })
    }
}

#[cfg(test)]
#[path = "select_rules_test.rs"]
mod select_rules_test;
