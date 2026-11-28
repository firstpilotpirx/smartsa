use cucumber::{given, then, when};
use rule_checker::core::domain::check_pair::CheckPair;

use super::fakes::Reply;
use super::world::{CheckWorld, java_method, query_rule};

fn reply(word: &str) -> Reply {
    match word {
        "violation" => Reply::Violation,
        "no violation" => Reply::NoViolation,
        other => panic!("no reply is known for {other:?}"),
    }
}

#[given(expr = "a rule with {int} votes")]
fn rule_with_votes(world: &mut CheckWorld, votes: u32) {
    world.pairs[0].rule.votes = votes;
}

#[given(
    regex = r"^a model that answers ((?:no violation|violation)(?:, (?:no violation|violation))*)$"
)]
fn model_answers(world: &mut CheckWorld, answers: String) {
    let mut script = world.model.script.lock().unwrap();
    script.extend(answers.split(", ").map(reply));
}

#[given("a model that answers with plain text and no readable answer")]
fn model_answers_plain_text(world: &mut CheckWorld) {
    world.model.default = Reply::Unreadable;
}

#[given("a model that fails the first request with a server error and then answers violation")]
fn model_fails_once(world: &mut CheckWorld) {
    let mut script = world.model.script.lock().unwrap();
    script.extend([Reply::ServerError, Reply::Violation]);
}

#[given("a model that always fails with a server error")]
fn model_always_fails(world: &mut CheckWorld) {
    world.model.default = Reply::ServerError;
}

#[given(regex = r"^(\d+) retr(?:y|ies) allowed$")]
fn retries_allowed(world: &mut CheckWorld, retries: u32) {
    world.settings.retries = retries;
}

#[given(expr = "{int} pairs and a model that takes a while to answer")]
fn pairs_and_slow_model(world: &mut CheckWorld, count: usize) {
    world.pairs = (0..count)
        .map(|i| CheckPair {
            piece: java_method(&format!("src/Login{i}.java")),
            rule: query_rule(),
        })
        .collect();
    world.model.yields = 5;
}

#[given(regex = r"^(\d+) calls? allowed at once$")]
fn calls_at_once(world: &mut CheckWorld, parallel: usize) {
    world.settings.parallel = parallel;
}

#[given("a pair checked once and kept in the cache")]
async fn pair_checked_once(world: &mut CheckWorld) {
    world.model.default = Reply::Violation;
    world.check().await;
    assert_eq!(
        world.model.asked(),
        1,
        "the first check asks the model once"
    );
}

#[given("a cached violation whose line is not changed in the new diff")]
async fn cached_violation_on_unchanged_line(world: &mut CheckWorld) {
    world.model.default = Reply::Violation;
    world.settings.only_changed_lines = true;
    world.check().await;
    assert_eq!(
        world.outcome().findings.len(),
        1,
        "the first diff changed it"
    );
    world.pairs[0].piece.changed_lines = vec![40, 42, 43];
}

#[when(regex = r"^the pairs? (?:is|are) checked$")]
async fn pairs_are_checked(world: &mut CheckWorld) {
    world.check().await;
}

#[when("the rule's question changes and the pair is checked again")]
async fn question_changes(world: &mut CheckWorld) {
    "Does the method write to a field?".clone_into(&mut world.pairs[0].rule.question);
    world.check().await;
}

#[when("the pair is checked again with only changed lines reported")]
async fn checked_again_changed_lines(world: &mut CheckWorld) {
    world.settings.only_changed_lines = true;
    world.check().await;
}

#[when("the pair is checked again with the cache turned off")]
async fn checked_again_no_cache(world: &mut CheckWorld) {
    world.settings.cache_enabled = false;
    world.check().await;
}

#[then(expr = "the model is asked {int} times")]
fn model_asked_times(world: &mut CheckWorld, times: usize) {
    assert_eq!(world.model.asked(), times);
}

#[then(regex = r"^the model is asked again(?: for that pair)?$")]
fn model_asked_again(world: &mut CheckWorld) {
    assert_eq!(world.model.asked(), world.asked_before + 1);
}

#[then("the model is not asked again")]
fn model_not_asked_again(world: &mut CheckWorld) {
    assert_eq!(world.model.asked(), world.asked_before);
}

#[then(regex = r"^one finding is reported, from the (first|second) answer$")]
fn one_finding_from(world: &mut CheckWorld, which: String) {
    let number = if which == "first" { 1 } else { 2 };
    let findings = &world.outcome().findings;
    assert_eq!(findings.len(), 1, "findings: {findings:?}");
    assert_eq!(findings[0].reason, format!("answer {number}"));
    assert_eq!(findings[0].line, 41);
}

#[then("no finding is reported")]
fn no_finding(world: &mut CheckWorld) {
    let findings = &world.outcome().findings;
    assert!(findings.is_empty(), "findings: {findings:?}");
}

#[then(regex = r"^the summary counts (\d+) unchecked pairs?$")]
fn unchecked_counted(world: &mut CheckWorld, unchecked: u64) {
    assert_eq!(world.outcome().unchecked, unchecked);
}

#[then("the check goes on to the end")]
fn check_goes_on(world: &mut CheckWorld) {
    world.outcome();
}

#[then(expr = "{int} calls are open at the same time")]
fn calls_open(world: &mut CheckWorld, open: usize) {
    assert_eq!(
        world
            .model
            .max_open
            .load(std::sync::atomic::Ordering::SeqCst),
        open
    );
}

#[then("no two calls are open at the same time")]
fn one_call_open(world: &mut CheckWorld) {
    assert_eq!(
        world
            .model
            .max_open
            .load(std::sync::atomic::Ordering::SeqCst),
        1
    );
}
