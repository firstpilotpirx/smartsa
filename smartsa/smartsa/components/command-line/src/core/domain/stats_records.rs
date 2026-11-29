use super::call_line::{Answer, CallKind, CallLine};
use super::decision::Decision;
use super::pair::Pair;
use super::pairing::Pairing;
use super::piece::Piece;
use super::stats_record::StatsRecord;

/// The facts of a run every stats record repeats.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct RunFacts {
    /// The run's start time, RFC 3339 in UTC.
    pub time: String,
    pub version: String,
    /// The commit at the top of the checked change; `None` for a diff file
    /// or standard input.
    pub commit: Option<String>,
    /// The mode text of the report header.
    pub mode: String,
    pub model: String,
}

/// One record per decision, in decision order: an asked pair takes the
/// answer of its call (rule, path and first line), `failed` when it stayed
/// unchecked or has no call.
#[must_use]
pub fn stats_records(
    facts: &RunFacts,
    pieces: &[Piece],
    decisions: &[Decision],
    calls: &[CallLine],
) -> Vec<StatsRecord> {
    decisions
        .iter()
        .filter_map(|decision| {
            let piece = pieces.get(decision.piece)?;
            let mut record = StatsRecord {
                time: facts.time.clone(),
                version: facts.version.clone(),
                commit: facts.commit.clone(),
                mode: facts.mode.clone(),
                model: facts.model.clone(),
                file: piece.path.clone(),
                piece: piece.name.clone(),
                scope: piece.scope.as_str().to_owned(),
                language: piece.language.clone(),
                first_line: piece.first_line,
                last_line: piece.last_line,
                rule: decision.rule_id.clone(),
                result: decision.result.clone(),
                answer: None,
                cached: false,
                ms: None,
            };
            if decision.result == Decision::ASKED {
                let call = calls.iter().find(|call| {
                    call.rule_id == decision.rule_id
                        && call.path == piece.path
                        && call.line == piece.first_line
                });
                answer(&mut record, call);
            }
            Some(record)
        })
        .collect()
}

/// The decisions with `no_pair` for each asked pair whose two-file rule
/// found no pair piece.
#[must_use]
pub fn with_no_pair(mut decisions: Vec<Decision>, pairs: &[Pair]) -> Vec<Decision> {
    for decision in &mut decisions {
        let missing = pairs.iter().any(|pair| {
            pair.piece == decision.piece
                && pair.rule_id == decision.rule_id
                && matches!(pair.pairing, Some(Pairing::Missing(_)))
        });
        if missing && decision.result == Decision::ASKED {
            Decision::NO_PAIR.clone_into(&mut decision.result);
        }
    }
    decisions
}

/// Fills the answer, the cache flag and the call time of an asked record.
fn answer(record: &mut StatsRecord, call: Option<&CallLine>) {
    let text = match call.and_then(|call| call.answer) {
        Some(Answer::Violation) => "violation",
        Some(Answer::Ok) => "ok",
        None => "failed",
    };
    record.answer = Some(text.to_owned());
    match call.map(|call| call.kind) {
        Some(CallKind::Cached) => record.cached = true,
        Some(CallKind::Took(took)) if text != "failed" => {
            record.ms = Some(u64::try_from(took.as_millis()).unwrap_or(u64::MAX));
        }
        _ => {}
    }
}

#[cfg(test)]
#[path = "stats_records_test.rs"]
mod stats_records_test;
