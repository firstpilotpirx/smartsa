//! Steps of the run-stats capability on the command line: a check run over
//! fake changed code and a fake check, its stats file read back from the
//! scenario's folder.
//!
//! Fixture lines these steps add, served by the fake settings source and
//! the fake code:
//!
//! ```text
//! name_regex: P01 | ^Get     # P01's Go language set has this name regex
//! check: error               # the fake check answers every call with an error
//! ```

use std::path::PathBuf;

use cucumber::{given, then, when};
use serde_json::Value;

use super::world::CliWorld;

/// The default stats folder under the run's folder.
const STATS_DIR: &str = ".smartsa/stats";
/// The Go file of the stats scenarios.
const GO_FILE: &str = "src/user/store.go";
/// The method rule of the stats scenarios.
const RULE: (&str, &str) = ("P01", "Getter with a side effect");

/// Adds fixture lines, starting a valid settings file when there is none.
fn add_lines(world: &mut CliWorld, lines: &str) {
    let fixture = world
        .fixture
        .get_or_insert_with(|| "base: main\nbase_origin: default\n".to_owned());
    fixture.push_str(lines);
}

fn method_rule(world: &mut CliWorld) {
    let (id, name) = RULE;
    world.rules = vec![id.into()];
    add_lines(world, &format!("rule: {id} | method | 1 | {name}\n"));
}

#[given("a git repository whose last commit changes a Go method that a turned-on rule fits")]
fn fitting_go_method(world: &mut CliWorld) {
    add_lines(
        world,
        &format!("piece: {GO_FILE} | go | method | GetUser | 3 | 9\n"),
    );
    method_rule(world);
}

#[given(expr = "a git repository whose last commit changes the Go method {word}")]
fn named_go_method(world: &mut CliWorld, name: String) {
    add_lines(
        world,
        &format!("piece: {GO_FILE} | go | method | {name} | 3 | 9\n"),
    );
}

#[given("a method rule P01 for Go whose name regex matches names that start with Get")]
fn rule_with_name_regex(world: &mut CliWorld) {
    method_rule(world);
    add_lines(world, &format!("name_regex: {} | ^Get\n", RULE.0));
}

#[given("a stub model server that answers every call with an error")]
fn failing_model_server(world: &mut CliWorld) {
    add_lines(world, "check: error\n");
}

#[when("smartsa checks the last commit")]
fn check_last_commit(world: &mut CliWorld) {
    world.run(&["--last-commit"]);
}

#[when("smartsa checks the last commit twice with the cache turned off")]
fn check_last_commit_twice(world: &mut CliWorld) {
    world.run(&["--last-commit", "--no-cache"]);
    assert!(
        matches!(world.code, Some(0 | 1)),
        "first run: {}",
        world.stderr
    );
    world.run(&["--last-commit", "--no-cache"]);
}

/// The files of the stats folder, sorted.
fn stats_files(world: &CliWorld) -> Vec<PathBuf> {
    let dir = world.folder().join(STATS_DIR);
    let Ok(entries) = std::fs::read_dir(&dir) else {
        return Vec::new();
    };
    let mut files: Vec<PathBuf> = entries
        .map(|entry| entry.expect("a stats folder entry").path())
        .collect();
    files.sort();
    files
}

/// The one stats file, named `YYYY-MM.jsonl`, and its text.
fn month_file(world: &CliWorld) -> (String, String) {
    let files = stats_files(world);
    let [path] = files.as_slice() else {
        panic!(
            "want one stats file in {STATS_DIR}, found {files:?}; stderr: {}",
            world.stderr
        );
    };
    let name = path
        .file_name()
        .and_then(|name| name.to_str())
        .expect("a UTF-8 file name")
        .to_owned();
    let month_name = name.len() == "YYYY-MM.jsonl".len()
        && path.extension().and_then(|ext| ext.to_str()) == Some("jsonl")
        && name
            .chars()
            .take(7)
            .enumerate()
            .all(|(at, c)| if at == 4 { c == '-' } else { c.is_ascii_digit() });
    assert!(month_name, "{name:?} is not YYYY-MM.jsonl");
    let text = std::fs::read_to_string(path).expect("the stats file");
    (name, text)
}

fn records(world: &CliWorld) -> Vec<Value> {
    let (_, text) = month_file(world);
    text.lines()
        .map(|line| serde_json::from_str(line).unwrap_or_else(|error| panic!("{line:?}: {error}")))
        .collect()
}

#[then("no stats file is written")]
fn no_stats_file(world: &mut CliWorld) {
    assert_eq!(stats_files(world), Vec::<PathBuf>::new(), "{}", world.stderr);
}

#[then(
    expr = "the record of {word} and {word} holds the result {word}, no answer and no call time"
)]
fn turned_away_record(world: &mut CliWorld, piece: String, rule: String, result: String) {
    let all = records(world);
    let found: Vec<&Value> = all
        .iter()
        .filter(|record| record["piece"] == piece.as_str() && record["rule"] == rule.as_str())
        .collect();
    let [record] = found.as_slice() else {
        panic!("want one record of {piece} and {rule}: {all:?}");
    };
    assert_eq!(record["result"], result.as_str(), "{record}");
    assert_eq!(record["answer"], Value::Null, "{record}");
    assert_eq!(record["ms"], Value::Null, "{record}");
}

#[then("the record of that pair holds the result asked and the answer failed")]
fn failed_record(world: &mut CliWorld) {
    let all = records(world);
    let [record] = all.as_slice() else {
        panic!("want one record: {all:?}");
    };
    assert_eq!(record["piece"], "GetUser", "{record}");
    assert_eq!(record["rule"], RULE.0, "{record}");
    assert_eq!(record["result"], "asked", "{record}");
    assert_eq!(record["answer"], "failed", "{record}");
}

#[then("the stats file of the month holds two records, one per run")]
fn two_records(world: &mut CliWorld) {
    let all = records(world);
    assert_eq!(all.len(), 2, "{all:?}");
    for record in &all {
        assert_eq!(record["piece"], "GetUser", "{record}");
        assert_eq!(record["rule"], RULE.0, "{record}");
        assert_eq!(record["result"], "asked", "{record}");
    }
}

#[then("each line of the file is one JSON object")]
fn each_line_is_an_object(world: &mut CliWorld) {
    let (name, text) = month_file(world);
    assert!(text.ends_with('\n'), "{name}: {text:?}");
    for line in text.lines() {
        let value: Value =
            serde_json::from_str(line).unwrap_or_else(|error| panic!("{line:?}: {error}"));
        assert!(value.is_object(), "{line:?} is not a JSON object");
    }
}
