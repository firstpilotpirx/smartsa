use std::time::Duration;

use futures::stream::{self, StreamExt};

use super::clock::Clock;
use super::llm_client::LlmClient;
use super::prompt_builder::PromptBuilder;
use super::verdict_cache::VerdictCache;
use super::verify::verify;
use crate::core::domain::answer::Answer;
use crate::core::domain::cache_key::CacheKey;
use crate::core::domain::call_error::CallError;
use crate::core::domain::check_pair::CheckPair;
use crate::core::domain::example::Verdict;
use crate::core::domain::finding::Finding;
use crate::core::domain::prompt::Prompt;

/// Entries unused this long are removed at the end of a run.
const PRUNE_AFTER_SECONDS: u64 = 30 * 24 * 60 * 60;
/// The most model ids an unknown-model failure lists.
const MAX_LISTED_MODELS: usize = 5;

/// How the pairs are checked.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CheckSettings {
    pub template: String,
    /// The change prompt template, for change pieces.
    pub change_template: String,
    /// The pair prompt template, for a pair with a pair piece.
    pub pair_template: String,
    pub model: String,
    /// The temperature as the settings wrote it.
    pub temperature: String,
    pub retries: u32,
    /// Model calls at the same time.
    pub parallel: usize,
    pub only_changed_lines: bool,
    pub cache_enabled: bool,
}

/// The ports a check runs on.
#[derive(Debug)]
pub struct CheckPorts<'a, L, C, K> {
    pub llm: &'a L,
    pub cache: &'a C,
    pub clock: &'a K,
}

/// How a pair got its answer.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CallOutcome {
    /// Asked; the time all its calls took.
    Took(Duration),
    Cached,
    Unchecked,
}

/// One pair's line in the verbose call list.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PairCall {
    pub rule_id: String,
    pub path: String,
    /// The piece's first line.
    pub line: u32,
    pub outcome: CallOutcome,
    /// The voted or cached verdict, before the answer is verified; `None`
    /// when the pair stayed unchecked.
    pub answer: Option<Verdict>,
}

/// The result of a check.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct CheckOutcome {
    /// In pair order.
    pub findings: Vec<Finding>,
    /// Requests sent to the model, retries included.
    pub calls: u64,
    pub cache_hits: u64,
    pub unchecked: u64,
    /// In pair order.
    pub per_pair: Vec<PairCall>,
}

/// Why a check stopped before asking.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CheckFailure {
    Unreachable,
    /// The server does not serve the model; up to five ids it does serve.
    UnknownModel {
        available: Vec<String>,
    },
}

/// Checks every pair. `step` is called once per finished pair with its rule
/// id and path.
///
/// # Errors
///
/// [`CheckFailure`] when the server cannot be reached or does not serve the
/// model, found before the first call.
pub async fn check_pairs<L: LlmClient, C: VerdictCache, K: Clock>(
    ports: &CheckPorts<'_, L, C, K>,
    settings: &CheckSettings,
    pairs: &[CheckPair],
    step: &mut dyn FnMut(&str, &str),
) -> Result<CheckOutcome, CheckFailure> {
    let builder = PromptBuilder::new(&settings.template)
        .with_change(&settings.change_template)
        .with_pair_template(&settings.pair_template);
    let asks: Vec<(Prompt, CacheKey)> = pairs
        .iter()
        .map(|pair| {
            let prompt = builder.build_pair(pair);
            let key = CacheKey::new(
                prompt.as_str(),
                &settings.model,
                &settings.temperature,
                pair.rule.votes,
            );
            (prompt, key)
        })
        .collect();
    let now = ports.clock.now();
    let mut slots = Vec::with_capacity(pairs.len());
    for (pair, (_, key)) in pairs.iter().zip(&asks) {
        let hit = if settings.cache_enabled {
            ports.cache.get(key, now).await
        } else {
            None
        };
        if hit.is_some() {
            step(&pair.rule.id, &pair.piece.path);
        }
        slots.push(hit.map(Slot::Cached));
    }
    let misses: Vec<usize> = (0..slots.len()).filter(|&i| slots[i].is_none()).collect();
    if !misses.is_empty() {
        preflight(ports.llm, &settings.model).await?;
    }
    let mut running = stream::iter(misses)
        .map(|i| {
            let prompt = &asks[i].0;
            let votes = pairs[i].rule.votes;
            async move { (i, ask_pair(ports, prompt, votes, settings.retries).await) }
        })
        .buffer_unordered(settings.parallel.max(1));
    while let Some((i, asked)) = running.next().await {
        step(&pairs[i].rule.id, &pairs[i].piece.path);
        if settings.cache_enabled
            && let Some(answer) = &asked.answer
        {
            ports
                .cache
                .put(&asks[i].1, &pairs[i].rule.id, answer, now)
                .await;
        }
        slots[i] = Some(Slot::Asked(asked));
    }
    if settings.cache_enabled {
        ports
            .cache
            .prune(now.saturating_sub(PRUNE_AFTER_SECONDS))
            .await;
    }
    Ok(outcome(pairs, slots, settings.only_changed_lines))
}

/// A pair's answer, from the cache or from the model.
enum Slot {
    Cached(Answer),
    Asked(Asked),
}

/// What asking the model for one pair gave.
struct Asked {
    /// The majority answer; `None` when no vote counted.
    answer: Option<Answer>,
    calls: u64,
    took: Duration,
}

/// Stops before any call when the server is down or lacks the model.
async fn preflight<L: LlmClient>(llm: &L, model: &str) -> Result<(), CheckFailure> {
    match llm.models().await {
        Err(CallError::Unreachable) => Err(CheckFailure::Unreachable),
        Ok(Some(ids)) if !ids.iter().any(|id| id == model) => Err(CheckFailure::UnknownModel {
            available: ids.into_iter().take(MAX_LISTED_MODELS).collect(),
        }),
        _ => Ok(()),
    }
}

/// Asks `votes` times, one after another, retrying a retryable failure up to
/// `retries` times; a vote with no readable answer does not count.
async fn ask_pair<L: LlmClient, C, K: Clock>(
    ports: &CheckPorts<'_, L, C, K>,
    prompt: &Prompt,
    votes: u32,
    retries: u32,
) -> Asked {
    let started = ports.clock.millis();
    let mut calls = 0;
    let mut counted = Vec::new();
    for _ in 0..votes.max(1) {
        for _ in 0..=retries {
            calls += 1;
            match ports.llm.ask(prompt).await {
                Ok(answer) => {
                    counted.push(answer);
                    break;
                }
                Err(CallError::Retryable) => {}
                Err(CallError::Unreadable | CallError::Unreachable) => break,
            }
        }
    }
    let took = Duration::from_millis(ports.clock.millis().saturating_sub(started));
    Asked {
        answer: majority(counted),
        calls,
        took,
    }
}

/// The first violating answer when more than half of the counted answers
/// report a violation, else the first answer that reports none.
fn majority(counted: Vec<Answer>) -> Option<Answer> {
    let violating = counted.iter().filter(|answer| answer.violation).count();
    let violation = violating * 2 > counted.len();
    counted
        .into_iter()
        .find(|answer| answer.violation == violation)
}

/// Verifies every answer and counts, in pair order.
fn outcome(
    pairs: &[CheckPair],
    slots: Vec<Option<Slot>>,
    only_changed_lines: bool,
) -> CheckOutcome {
    let mut result = CheckOutcome::default();
    for (pair, slot) in pairs.iter().zip(slots) {
        let (answer, outcome) = match slot {
            Some(Slot::Cached(answer)) => {
                result.cache_hits += 1;
                (Some(answer), CallOutcome::Cached)
            }
            Some(Slot::Asked(asked)) => {
                result.calls += asked.calls;
                let outcome = if asked.answer.is_some() {
                    CallOutcome::Took(asked.took)
                } else {
                    CallOutcome::Unchecked
                };
                (asked.answer, outcome)
            }
            None => (None, CallOutcome::Unchecked),
        };
        let verdict = answer.as_ref().map(|answer| {
            if answer.violation {
                Verdict::Violation
            } else {
                Verdict::Ok
            }
        });
        match answer {
            None => result.unchecked += 1,
            Some(answer) => result
                .findings
                .extend(verify(&answer, pair, only_changed_lines)),
        }
        result.per_pair.push(PairCall {
            rule_id: pair.rule.id.clone(),
            path: pair.piece.path.clone(),
            line: pair.piece.first_line,
            outcome,
            answer: verdict,
        });
    }
    result
}

#[cfg(test)]
#[path = "check_pairs_test.rs"]
mod check_pairs_test;
