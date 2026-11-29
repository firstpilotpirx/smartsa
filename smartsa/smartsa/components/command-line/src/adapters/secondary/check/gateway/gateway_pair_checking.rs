use std::time::{Duration, Instant};

use rule_checker::{
    CacheSettings, CallOutcome, CheckGateway, CheckPair, CheckRequest, Example, Finding,
    LlmSettings, PairCall, PieceInput, RuleInput, Severity, Verdict,
};

use crate::core::application::pair_checking::{CheckInput, CheckOutput, PairChecking};
use crate::core::application::run_failure::RunFailure;
use crate::core::domain::call_line::{Answer, CallKind, CallLine};
use crate::core::domain::check_item::CheckItem;
use crate::core::domain::finding::{Finding as RunFinding, FindingPair};
use crate::core::domain::piece::Piece;
use crate::core::domain::rule_example::RuleExample;

/// The checks of the Rule checker's gateway, as the command line asks them.
#[derive(Debug, Clone, Copy, Default)]
pub struct GatewayPairChecking;

impl GatewayPairChecking {
    #[must_use]
    pub fn new() -> Self {
        Self
    }
}

impl PairChecking for GatewayPairChecking {
    fn check(
        &self,
        input: &CheckInput,
        step: &mut dyn FnMut(&str, &str),
    ) -> Result<CheckOutput, RunFailure> {
        let started = Instant::now();
        let result = CheckGateway::check(&request(input), step).map_err(|error| RunFailure {
            text: error.text,
            hint: error.hint,
        })?;
        Ok(CheckOutput {
            findings: result.findings.into_iter().map(finding).collect(),
            calls: result.calls,
            cache_hits: result.cache_hits,
            unchecked: result.unchecked,
            calls_made: result.per_pair.into_iter().map(call_line).collect(),
            warnings: result.warnings,
            duration: started.elapsed(),
        })
    }
}

fn request(input: &CheckInput) -> CheckRequest {
    let config = &input.config;
    CheckRequest {
        llm: LlmSettings {
            url: config.llm_url.clone(),
            model: config.model.clone(),
            temperature: config.temperature.clone(),
            api_key: input.api_key.clone(),
            timeout: Duration::from_secs(u64::from(config.timeout_seconds)),
            retries: config.retries,
            parallel: usize::try_from(config.parallel).unwrap_or(1),
        },
        cache: CacheSettings {
            enabled: config.cache,
            dir: input.cwd.join(&config.cache_dir),
        },
        template: config.prompt_template.clone(),
        change_template: config.change_prompt_template.clone(),
        pair_template: config.pair_prompt_template.clone(),
        only_changed_lines: config.only_changed_lines,
        pairs: input.items.iter().map(pair).collect(),
    }
}

fn piece_input(piece: &Piece) -> PieceInput {
    PieceInput {
        path: piece.path.clone(),
        language: piece.language.clone(),
        package: piece.facts.package.clone(),
        class: piece.facts.class.clone(),
        function: piece.facts.function.clone(),
        signature: piece.facts.signature.clone(),
        scope: piece.scope.as_str().to_owned(),
        place: piece.facts.place.clone(),
        text: piece.text.clone(),
        first_line: piece.first_line,
        last_line: piece.last_line,
        changed_lines: piece.changed_lines.clone(),
        before: piece.before.as_ref().map(|before| before.text.clone()),
        before_first_line: piece.before.as_ref().map_or(0, |before| before.first_line),
        message: piece.message.clone(),
        line_numbers: None,
        before_line_numbers: None,
    }
}

/// The piece input of a class asked in its short form: the short lines with
/// their file lines, and the short form before the change when there is one.
fn short_input(piece: &Piece) -> PieceInput {
    let full = piece_input(piece);
    let Some(short) = &piece.short else {
        return full;
    };
    let before = short.before.as_ref();
    PieceInput {
        text: joined(&short.lines),
        line_numbers: Some(short.lines.iter().map(|(line, _)| *line).collect()),
        before: before.map(|lines| joined(lines)),
        before_first_line: before
            .and_then(|lines| lines.first())
            .map_or(0, |(line, _)| *line),
        before_line_numbers: before.map(|lines| lines.iter().map(|(line, _)| *line).collect()),
        ..full
    }
}

fn joined(lines: &[(u32, String)]) -> String {
    lines
        .iter()
        .map(|(_, text)| text.as_str())
        .collect::<Vec<_>>()
        .join("\n")
}

fn pair(item: &CheckItem) -> CheckPair {
    let rule = &item.rule;
    CheckPair {
        piece: if item.short {
            short_input(&item.piece)
        } else {
            piece_input(&item.piece)
        },
        rule: RuleInput {
            id: rule.id.clone(),
            name: rule.name.clone(),
            severity: severity(&rule.severity),
            votes: rule.votes,
            quote_required: rule.quote_required,
            report_unchanged_lines: rule.report_unchanged_lines,
            question: rule.prompt.question.clone(),
            violation_if: rule.prompt.violation_if.clone(),
            not_violation: rule.prompt.not_violation.clone(),
            examples: item.examples.iter().map(example).collect(),
        },
        pair: item.pair.as_ref().map(piece_input),
    }
}

fn severity(text: &str) -> Severity {
    match text {
        "warning" => Severity::Warning,
        "hint" => Severity::Hint,
        _ => Severity::Error,
    }
}

fn severity_text(severity: Severity) -> &'static str {
    match severity {
        Severity::Error => "error",
        Severity::Warning => "warning",
        Severity::Hint => "hint",
    }
}

fn example(example: &RuleExample) -> Example {
    Example {
        verdict: if example.verdict == "violation" {
            Verdict::Violation
        } else {
            Verdict::Ok
        },
        code: example.code.clone(),
        quote: example.quote.clone(),
        reason: example.reason.clone(),
    }
}

fn finding(finding: Finding) -> RunFinding {
    RunFinding {
        path: finding.path,
        line: finding.line,
        column: finding.column,
        severity: severity_text(finding.severity).to_owned(),
        rule_id: finding.rule_id,
        rule_name: finding.rule_name,
        place: finding.place,
        quote: finding.quote,
        reason: finding.reason,
        pair: finding.pair.map(|place| FindingPair {
            path: place.path,
            line: place.line,
            name: place.name,
        }),
    }
}

fn call_line(call: PairCall) -> CallLine {
    CallLine {
        rule_id: call.rule_id,
        path: call.path,
        line: call.line,
        kind: match call.outcome {
            CallOutcome::Took(took) => CallKind::Took(took),
            CallOutcome::Cached => CallKind::Cached,
            CallOutcome::Unchecked => CallKind::Unchecked,
        },
        answer: call.answer.map(|verdict| match verdict {
            Verdict::Violation => Answer::Violation,
            Verdict::Ok => Answer::Ok,
        }),
    }
}
