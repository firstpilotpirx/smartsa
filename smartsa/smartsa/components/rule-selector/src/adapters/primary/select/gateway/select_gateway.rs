use super::decision_view::DecisionView;
use super::language_set_spec::LanguageSetSpec;
use super::line_limit_spec::LineLimitSpec;
use super::pair_view::PairView;
use super::piece_spec::PieceSpec;
use super::rule_spec::RuleSpec;
use super::select_error::SelectError;
use super::select_request::SelectRequest;
use crate::core::application::select_rules::SelectRules;
use crate::core::domain::compiled_rule::CompiledRule;
use crate::core::domain::compiled_set::CompiledSet;
use crate::core::domain::line_limit::LineLimit;
use crate::core::domain::pattern::{compile_globs, compile_regex};
use crate::core::domain::pattern_error::PatternError;
use crate::core::domain::piece::Piece;

/// The rule selector as other components call it: compile once, then select.
#[derive(Debug, Clone)]
pub struct SelectGateway {
    rules: SelectRules,
}

impl SelectGateway {
    /// Compiles every pattern of `request` once.
    ///
    /// # Errors
    ///
    /// The first pattern that does not compile, naming its rule and key.
    pub fn new(request: &SelectRequest) -> Result<Self, SelectError> {
        let rules = request
            .rules
            .iter()
            .map(compile_rule)
            .collect::<Result<Vec<_>, _>>()?;
        Ok(Self {
            rules: SelectRules::new(rules, limit(request.lines)),
        })
    }

    /// The pairs in piece order, then in rule order.
    #[must_use]
    pub fn select(&self, pieces: &[PieceSpec]) -> Vec<PairView> {
        let pieces: Vec<Piece> = pieces.iter().map(piece).collect();
        self.rules
            .select(&pieces)
            .into_iter()
            .map(|pair| PairView {
                piece: pair.piece,
                rule_id: pair.rule_id,
                rule_name: pair.rule_name,
                votes: pair.votes,
                short: pair.short,
            })
            .collect()
    }

    /// The detector result of every piece and rule that applies to it, in
    /// piece order, then in rule order.
    #[must_use]
    pub fn explain(&self, pieces: &[PieceSpec]) -> Vec<DecisionView> {
        let pieces: Vec<Piece> = pieces.iter().map(piece).collect();
        self.rules
            .explain(&pieces)
            .into_iter()
            .map(|decision| DecisionView {
                piece: decision.piece,
                rule_id: decision.rule_id,
                result: decision.result.as_str().to_owned(),
            })
            .collect()
    }
}

fn limit(spec: LineLimitSpec) -> LineLimit {
    LineLimit {
        min: spec.min,
        max: spec.max,
    }
}

fn piece(spec: &PieceSpec) -> Piece {
    Piece {
        path: spec.path.clone(),
        language: spec.language.clone(),
        scope: spec.scope.clone(),
        name: spec.name.clone(),
        text: spec.text.clone(),
        first_line: spec.first_line,
        last_line: spec.last_line,
        has_message: spec.has_message,
        short_lines: spec.short_lines,
    }
}

fn compile_rule(spec: &RuleSpec) -> Result<CompiledRule, PatternError> {
    let sets = spec
        .language_sets
        .iter()
        .enumerate()
        .map(|(position, set)| compile_set(&spec.id, position, set))
        .collect::<Result<Vec<_>, _>>()?;
    Ok(CompiledRule {
        id: spec.id.clone(),
        name: spec.name.clone(),
        scope: spec.scope.clone(),
        lines: spec.lines.map(limit),
        votes: spec.votes,
        needs_message: spec.needs_message,
        sets,
    })
}

/// One set, each pattern under its key `rules.<id>.language_sets[<n>].<field>`.
fn compile_set(
    rule: &str,
    position: usize,
    spec: &LanguageSetSpec,
) -> Result<CompiledSet, PatternError> {
    let key = format!("rules.{rule}.language_sets[{position}]");
    let regex = |field: &str, text: &Option<String>| {
        text.as_deref()
            .map(|text| compile_regex(text, rule, &format!("{key}.{field}")))
            .transpose()
    };
    let paths = match &spec.paths {
        Some(globs) if !globs.is_empty() => {
            Some(compile_globs(globs, rule, &format!("{key}.paths"))?)
        }
        _ => None,
    };
    Ok(CompiledSet {
        languages: spec.languages.clone(),
        paths,
        name: regex("name_regex", &spec.name_regex)?,
        body: regex("body_regex", &spec.body_regex)?,
        skip: regex("skip_if_regex", &spec.skip_if_regex)?,
    })
}
