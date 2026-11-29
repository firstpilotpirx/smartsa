use rule_selector::{
    LanguageSetSpec, LineLimitSpec, PairView, PieceSpec, RuleSpec, SelectGateway, SelectRequest,
};

use crate::core::application::rule_choice::RuleChoice;
use crate::core::application::rule_selection::RuleSelection;
use crate::core::application::run_failure::RunFailure;
use crate::core::domain::decision::Decision;
use crate::core::domain::language_filter::LanguageFilter;
use crate::core::domain::line_limit::LineLimit;
use crate::core::domain::pair::Pair;
use crate::core::domain::piece::Piece;
use crate::core::domain::rule_filter::RuleFilter;

/// Rule selection that calls Rule selector's primary select gateway; the
/// gateway compiles the rules' patterns once per run.
#[derive(Debug, Clone, Copy, Default)]
pub struct GatewayRuleSelection;

impl GatewayRuleSelection {
    #[must_use]
    pub fn new() -> Self {
        Self
    }
}

impl RuleSelection for GatewayRuleSelection {
    fn select(&self, choice: &RuleChoice, pieces: &[Piece]) -> Result<Vec<Pair>, RunFailure> {
        let gateway = SelectGateway::new(&request(choice)).map_err(|error| RunFailure {
            text: error.text().to_owned(),
            hint: error.hint().to_owned(),
        })?;
        let specs: Vec<PieceSpec> = pieces.iter().map(piece_spec).collect();
        Ok(gateway.select(&specs).into_iter().map(pair).collect())
    }

    fn explain(&self, choice: &RuleChoice, pieces: &[Piece]) -> Result<Vec<Decision>, RunFailure> {
        let gateway = SelectGateway::new(&request(choice)).map_err(|error| RunFailure {
            text: error.text().to_owned(),
            hint: error.hint().to_owned(),
        })?;
        let specs: Vec<PieceSpec> = pieces.iter().map(piece_spec).collect();
        Ok(gateway
            .explain(&specs)
            .into_iter()
            .map(|view| Decision {
                piece: view.piece,
                rule_id: view.rule_id,
                result: view.result,
            })
            .collect())
    }
}

fn request(choice: &RuleChoice) -> SelectRequest {
    SelectRequest {
        rules: choice.rules.iter().map(rule_spec).collect(),
        lines: limit(choice.lines),
    }
}

fn limit(lines: LineLimit) -> LineLimitSpec {
    LineLimitSpec {
        min: lines.min,
        max: lines.max,
    }
}

fn rule_spec(rule: &RuleFilter) -> RuleSpec {
    RuleSpec {
        id: rule.id.clone(),
        name: rule.name.clone(),
        scope: rule.scope.clone(),
        lines: rule.lines.map(limit),
        votes: rule.votes,
        needs_message: rule.needs_message,
        language_sets: rule.language_sets.iter().map(language_set).collect(),
    }
}

fn language_set(set: &LanguageFilter) -> LanguageSetSpec {
    LanguageSetSpec {
        languages: set.languages.clone(),
        paths: set.paths.clone(),
        name_regex: set.name_regex.clone(),
        body_regex: set.body_regex.clone(),
        skip_if_regex: set.skip_if_regex.clone(),
    }
}

fn piece_spec(piece: &Piece) -> PieceSpec {
    PieceSpec {
        path: piece.path.clone(),
        language: piece.language.clone(),
        scope: piece.scope.as_str().to_owned(),
        name: piece.name.clone(),
        text: piece.text.clone(),
        first_line: piece.first_line,
        last_line: piece.last_line,
        has_message: piece.has_message(),
        short_lines: piece
            .short
            .as_ref()
            .map(|short| u32::try_from(short.lines.len()).unwrap_or(u32::MAX)),
    }
}

fn pair(view: PairView) -> Pair {
    Pair {
        piece: view.piece,
        rule_id: view.rule_id,
        rule_name: view.rule_name,
        votes: view.votes,
        pairing: None,
        short: view.short,
    }
}
