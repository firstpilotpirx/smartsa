//! Steps of the Java base rules: the Java sample project with three planted
//! violations and three near misses per rule, read and stubbed the way the
//! start-rules steps do it.
//!
//! The folder `tests/fixtures/base-rules/java/` holds the sample sources and
//! a manifest `expected.tsv` in the start-rules format (`start_rules.rs`).
//! Each piece is asked in the language of its file: `java` for a `.java`
//! file, the config language for a config file.

use std::collections::BTreeSet;
use std::path::Path;

use cucumber::{given, then};

use super::rule_check::stub;
use super::start_rules::{
    config_language, example_with_one_rule, findings, load_folder, planted, report, rule_name,
    Found,
};
use super::world::E2eWorld;

const BASE_SAMPLES: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/fixtures/base-rules");

/// The folder of the Java base samples.
const JAVA: &str = "java";

const REASON: &str = "the planted piece breaks the rule";

/// The code language a piece of `file` is asked in.
fn piece_language(file: &str) -> &'static str {
    if Path::new(file)
        .extension()
        .is_some_and(|ext| ext == "java")
    {
        JAVA
    } else {
        config_language(file)
    }
}

// ---------------------------------------------------------------- Given

#[given(regex = r"^a git repository holding the Java base samples(?:, with .*)?$")]
fn base_samples(world: &mut E2eWorld) {
    let folder = Path::new(BASE_SAMPLES).join(JAVA);
    load_folder(world, &folder, JAVA.to_owned());
}

#[given(expr = "a settings file that turns on only the rule {word}")]
fn only_rule(world: &mut E2eWorld, id: String) {
    example_with_one_rule(world, id);
}

#[given(expr = "a stub model server that reports a violation for each planted piece of {word}")]
fn stub_planted_of(world: &mut E2eWorld, id: String) {
    let pieces: Vec<_> = world
        .start
        .pieces
        .iter()
        .filter(|piece| piece.planted && piece.rule_id == id)
        .cloned()
        .collect();
    assert!(!pieces.is_empty(), "no planted piece of {id}");
    let stub = stub(world);
    for piece in &pieces {
        let rule = format!("RULE: {}", rule_name(&piece.rule_id));
        let answer = serde_json::json!({
            "violation": true,
            "line": piece.line,
            "quote": piece.quote,
            "reason": REASON,
        });
        stub.answer_when_all(&[&rule, &piece.name], &format!("```json\n{answer}\n```"));
    }
}

// ---------------------------------------------------------------- Then

#[then("the model server was asked about each planted piece and each near miss with its own rule")]
fn asked_about_each_base(world: &mut E2eWorld) {
    let all = report(world);
    let chats = world
        .llm
        .as_ref()
        .expect("the scenario started a stub model server")
        .chat_requests();
    let missing: Vec<String> = world
        .start
        .pieces
        .iter()
        .filter(|piece| {
            // A test of a two-file rule is asked with its tested method.
            let code = if piece.pair_file.is_empty() {
                format!("CODE TO CHECK ({}, ", piece_language(&piece.file))
            } else {
                format!("THE TESTED METHOD ({}, lines ", piece.pair_file)
            };
            let rule = format!("RULE: {}", rule_name(&piece.rule_id));
            !chats.iter().any(|r| {
                r.body.contains(&rule) && r.body.contains(&code) && r.body.contains(&piece.name)
            })
        })
        .map(|piece| format!("{} {} ({})", piece.rule_id, piece.name, piece.file))
        .collect();
    assert!(
        missing.is_empty(),
        "pieces never asked with their rule ({} requests): {missing:#?}\n{all}",
        chats.len()
    );
}

#[then(expr = "the report lists three {word} findings, each a warning")]
fn three_warnings(world: &mut E2eWorld, id: String) {
    let all = report(world);
    let found: BTreeSet<Found> = findings(world)
        .into_iter()
        .filter(|(_, _, rule, _)| *rule == id)
        .collect();
    let expected: BTreeSet<Found> = planted(world)
        .into_iter()
        .filter(|(_, _, rule, _)| *rule == id)
        .collect();
    assert_eq!(expected.len(), 3, "three planted rows of {id} in the manifest");
    assert_eq!(found, expected, "the {id} findings:\n{all}");
    let marker = format!(" {id} ");
    let not_warning: Vec<&str> = world
        .output()
        .stdout
        .lines()
        .filter(|line| line.contains(&marker) && !line.contains("[warn]"))
        .collect();
    assert!(
        not_warning.is_empty(),
        "{id} findings that are not warnings: {not_warning:?}\n{all}"
    );
}
