use futures::executor::block_on;

use super::{CallOutcome, CheckPorts, CheckSettings, check_pairs};
use crate::core::application::clock::Clock;
use crate::core::application::llm_client::LlmClient;
use crate::core::application::verdict_cache::{NoCache, VerdictCache};
use crate::core::domain::answer::Answer;
use crate::core::domain::cache_key::CacheKey;
use crate::core::domain::call_error::CallError;
use crate::core::domain::check_pair::CheckPair;
use crate::core::domain::example::Verdict;
use crate::core::domain::piece_input::PieceInput;
use crate::core::domain::prompt::Prompt;
use crate::core::domain::rule_input::RuleInput;
use crate::core::domain::severity::Severity;

/// A model that gives the same result to every call.
struct FixedModel(Result<Answer, CallError>);

impl LlmClient for FixedModel {
    fn ask(&self, _prompt: &Prompt) -> impl Future<Output = Result<Answer, CallError>> {
        std::future::ready(self.0.clone())
    }

    fn models(&self) -> impl Future<Output = Result<Option<Vec<String>>, CallError>> {
        std::future::ready(Ok(None))
    }
}

/// A cache that holds one answer for every key.
struct FullCache(Answer);

impl VerdictCache for FullCache {
    fn get(&self, _key: &CacheKey, _now: u64) -> impl Future<Output = Option<Answer>> {
        std::future::ready(Some(self.0.clone()))
    }

    fn put(
        &self,
        _key: &CacheKey,
        _rule_id: &str,
        _answer: &Answer,
        _now: u64,
    ) -> impl Future<Output = ()> {
        std::future::ready(())
    }

    fn prune(&self, _older_than: u64) -> impl Future<Output = ()> {
        std::future::ready(())
    }
}

struct StillClock;

impl Clock for StillClock {
    fn now(&self) -> u64 {
        1_000
    }

    fn millis(&self) -> u64 {
        0
    }
}

fn settings(cache_enabled: bool) -> CheckSettings {
    CheckSettings {
        template: "{question}".to_owned(),
        change_template: "{question}".to_owned(),
        pair_template: "{question}".to_owned(),
        model: "stub".to_owned(),
        temperature: "0".to_owned(),
        retries: 0,
        parallel: 1,
        only_changed_lines: false,
        cache_enabled,
    }
}

fn pair() -> CheckPair {
    CheckPair {
        piece: PieceInput {
            path: "user.go".to_owned(),
            language: "go".to_owned(),
            package: String::new(),
            class: String::new(),
            function: "GetUser".to_owned(),
            signature: String::new(),
            scope: "method".to_owned(),
            place: String::new(),
            text: "func GetUser() {}".to_owned(),
            first_line: 3,
            last_line: 3,
            changed_lines: vec![3],
            before: None,
            before_first_line: 0,
            message: None,
            line_numbers: None,
            before_line_numbers: None,
        },
        rule: RuleInput {
            id: "P01".to_owned(),
            name: "Getter".to_owned(),
            severity: Severity::Error,
            votes: 1,
            quote_required: false,
            report_unchanged_lines: false,
            question: "Does it?".to_owned(),
            violation_if: vec![],
            not_violation: vec![],
            examples: vec![],
        },
        pair: None,
    }
}

fn answer(violation: bool) -> Answer {
    Answer {
        violation,
        ..Answer::default()
    }
}

fn run<L: LlmClient, C: VerdictCache>(llm: &L, cache: &C, cache_enabled: bool) -> super::PairCall {
    let ports = CheckPorts {
        llm,
        cache,
        clock: &StillClock,
    };
    let outcome = block_on(check_pairs(
        &ports,
        &settings(cache_enabled),
        &[pair()],
        &mut |_, _| {},
    ))
    .expect("the check runs");
    outcome.per_pair.into_iter().next().expect("one pair call")
}

#[test]
fn an_asked_pair_holds_the_voted_verdict() {
    let call = run(&FixedModel(Ok(answer(true))), &NoCache, false);
    assert_eq!(call.answer, Some(Verdict::Violation));
    assert!(matches!(call.outcome, CallOutcome::Took(_)));
}

#[test]
fn an_asked_pair_with_no_violation_holds_ok() {
    let call = run(&FixedModel(Ok(answer(false))), &NoCache, false);
    assert_eq!(call.answer, Some(Verdict::Ok));
}

#[test]
fn an_unchecked_pair_holds_no_verdict() {
    let call = run(&FixedModel(Err(CallError::Unreadable)), &NoCache, false);
    assert_eq!(call.answer, None);
    assert_eq!(call.outcome, CallOutcome::Unchecked);
}

#[test]
fn a_cached_pair_holds_the_cached_verdict() {
    let call = run(
        &FixedModel(Err(CallError::Unreadable)),
        &FullCache(answer(true)),
        true,
    );
    assert_eq!(call.answer, Some(Verdict::Violation));
    assert_eq!(call.outcome, CallOutcome::Cached);
}
