//! Steps of the run-stats capability: a temp git repository with invented Go
//! code, invented method rules, a stub model server, and the stats file of
//! the month read back from the scenario's folder.

use std::fs;
use std::path::PathBuf;

use cucumber::{given, then, when};
use serde_json::Value;

use super::code_pieces::{git, init_repo, write_settings_and_rules};
use super::world::E2eWorld;

/// The default stats folder under the run's folder.
const STATS_DIR: &str = ".smartsa/stats";
/// The Go file of the `GetUser` scenarios.
const STORE_FILE: &str = "src/user/store.go";
/// The method `GetUser` on lines 3 to 9; line 4 holds the mark the change bumps.
const STORE_BEFORE: &str = "package user\n\nfunc GetUser() int {\n\tvalue := 1 // mark-GetUser\n\tvalue += 1\n\tvalue += 2\n\tvalue += 3\n\treturn value\n}\n";
const STORE_AFTER: &str = "package user\n\nfunc GetUser() int {\n\tvalue := 2 // mark-GetUser\n\tvalue += 1\n\tvalue += 2\n\tvalue += 3\n\treturn value\n}\n";
/// The stub's violation answer for `GetUser`.
const VIOLATION: &str = "{\"violation\": true, \"line\": 4, \"quote\": \"value := 2\", \"reason\": \"the getter changes a value\"}";

/// The text of an invented method rule for `language`, with an optional name regex.
fn rule_text(id: &str, language: &str, name_regex: Option<&str>) -> String {
    let regex = name_regex.map_or_else(|| "null".to_owned(), |text| format!("'{text}'"));
    format!(
        "# An invented rule of the tests.\nid: {id}\nname: Invented rule {id}\nseverity: error\nscope: method\nlines: null\nvotes: 1\nquote_required: false\ncallee_signatures: false\nneeds_message: false\nreport_unchanged_lines: false\npair: null\nprompt:\n  question: Is this code wrong?\n  violation_if:\n    - it is wrong\n  not_violation:\n    - it is right\nlanguage_sets:\n  - languages: [{language}]\n    paths: null\n    name_regex: {regex}\n    body_regex: null\n    skip_if_regex: null\n    pair_paths: null\n    examples: []\n"
    )
}

fn add_rule(world: &mut E2eWorld, id: &str, language: &str, name_regex: Option<&str>) {
    let text = rule_text(id, language, name_regex);
    world.code.fixture_rules.push((id.to_owned(), text));
}

fn commit_all(world: &E2eWorld, message: &str) {
    git(world, &["add", "-A"]);
    git(world, &["commit", "-q", "-m", message]);
}

/// A repository whose last commit changes `GetUser` of lines 3 to 9.
fn store_repo(world: &E2eWorld) {
    init_repo(world);
    world.write_file(STORE_FILE, STORE_BEFORE);
    commit_all(world, "add the store");
    world.write_file(STORE_FILE, STORE_AFTER);
    commit_all(world, "change GetUser");
}

fn run_text(world: &E2eWorld) -> String {
    let out = world.output();
    format!("stdout:\n{}\nstderr:\n{}", out.stdout, out.stderr)
}

/// The files of the stats folder, sorted.
fn stats_files(world: &E2eWorld) -> Vec<PathBuf> {
    let Ok(entries) = fs::read_dir(world.path().join(STATS_DIR)) else {
        return Vec::new();
    };
    let mut files: Vec<PathBuf> = entries
        .map(|entry| entry.expect("a stats folder entry").path())
        .collect();
    files.sort();
    files
}

/// The records of the one stats file of the month.
fn records(world: &E2eWorld) -> Vec<Value> {
    let files = stats_files(world);
    let [path] = files.as_slice() else {
        panic!(
            "want one stats file in {STATS_DIR}, found {files:?}\n{}",
            run_text(world)
        );
    };
    let text = fs::read_to_string(path).expect("read the stats file");
    text.lines()
        .map(|line| serde_json::from_str(line).unwrap_or_else(|error| panic!("{line:?}: {error}")))
        .collect()
}

fn record_of<'a>(all: &'a [Value], piece: &str, rule: &str) -> &'a Value {
    let found: Vec<&Value> = all
        .iter()
        .filter(|record| record["piece"] == piece && record["rule"] == rule)
        .collect();
    let [record] = found.as_slice() else {
        panic!("want one record of {piece} and {rule}: {all:?}");
    };
    record
}

// ---------------------------------------------------------------- Given

#[given("a method rule P01 for Go whose name regex matches names that start with Get")]
fn rule_p01_get(world: &mut E2eWorld) {
    add_rule(world, "P01", "go", Some("^Get"));
}

#[given("a method rule P02 for Python")]
fn rule_p02_python(world: &mut E2eWorld) {
    add_rule(world, "P02", "python", None);
}

#[given("a git repository whose last commit changes the Go method GetUser of lines 3 to 9")]
fn get_user_repo(world: &mut E2eWorld) {
    store_repo(world);
}

#[given("a method rule P01 for Go that fits it")]
fn rule_p01_fits(world: &mut E2eWorld) {
    add_rule(world, "P01", "go", None);
}

#[given("a stub model server that reports a violation")]
fn stub_violation(world: &mut E2eWorld) {
    super::rule_check::stub(world).answer_when("GetUser", VIOLATION);
}

#[given("a git repository whose last commit changes a Go method that a turned-on rule fits")]
fn fitting_go_method(world: &mut E2eWorld) {
    store_repo(world);
    add_rule(world, "P01", "go", None);
}

#[given("a pair checked once and kept in the cache")]
fn checked_once(world: &mut E2eWorld) {
    init_repo(world);
    world.write_file(STORE_FILE, STORE_BEFORE);
    commit_all(world, "add the store");
    git(world, &["checkout", "-q", "-b", "feature"]);
    world.write_file(STORE_FILE, STORE_AFTER);
    commit_all(world, "change GetUser");
    add_rule(world, "P01", "go", None);
    write_settings_and_rules(world);
    super::rule_check::stub(world).answer_when("GetUser", VIOLATION);
    world.set_env("SMARTSA_MODEL", super::stub_llm::STUB_MODELS[0]);
    world.run(&[]);
    assert_eq!(
        world.output().code,
        Some(1),
        "the first run did not report the violation:\n{}",
        run_text(world)
    );
}

// ---------------------------------------------------------------- When

#[when("smartsa checks the last commit with the no-stats option")]
fn check_no_stats(world: &mut E2eWorld) {
    write_settings_and_rules(world);
    world.set_env("SMARTSA_MODEL", super::stub_llm::STUB_MODELS[0]);
    world.run(&[
        "--last-commit".to_owned(),
        "--no-cache".to_owned(),
        "--no-stats".to_owned(),
    ]);
}

// ---------------------------------------------------------------- Then

#[then(
    "the stats file holds two records, both of the rule P01, one for GetUser and one for SaveUser"
)]
fn two_p01_records(world: &mut E2eWorld) {
    let all = records(world);
    let p01: Vec<&Value> = all
        .iter()
        .filter(|record| record["rule"] == "P01")
        .collect();
    assert_eq!(p01.len(), 2, "P01 records: {all:?}");
    let mut pieces: Vec<&str> = p01
        .iter()
        .map(|record| record["piece"].as_str().expect("a piece name"))
        .collect();
    pieces.sort_unstable();
    assert_eq!(pieces, ["GetUser", "SaveUser"], "{all:?}");
    assert_eq!(
        record_of(&all, "GetUser", "P01")["result"],
        "asked",
        "{all:?}"
    );
    assert_eq!(
        record_of(&all, "SaveUser", "P01")["result"],
        "name_regex",
        "{all:?}"
    );
}

#[then("it holds no record of the rule P02")]
fn no_p02_record(world: &mut E2eWorld) {
    let all = records(world);
    assert!(
        all.iter().all(|record| record["rule"] != "P02"),
        "a record of P02: {all:?}"
    );
}

#[then(
    "the record of GetUser and P01 holds the file, the name GetUser, the scope method, the language go and the lines 3-9"
)]
fn get_user_record_piece(world: &mut E2eWorld) {
    let all = records(world);
    let record = record_of(&all, "GetUser", "P01");
    assert_eq!(record["file"], STORE_FILE, "{record}");
    assert_eq!(record["scope"], "method", "{record}");
    assert_eq!(record["language"], "go", "{record}");
    assert_eq!(record["lines"], "3-9", "{record}");
}

#[then("it holds the result asked, the answer violation, not cached, and a call time")]
fn get_user_record_answer(world: &mut E2eWorld) {
    let all = records(world);
    let record = record_of(&all, "GetUser", "P01");
    assert_eq!(record["result"], "asked", "{record}");
    assert_eq!(record["answer"], "violation", "{record}");
    assert_eq!(record["cached"], false, "{record}");
    assert!(record["ms"].is_u64(), "no call time: {record}");
}

#[then(
    "the second run's record of that pair holds the answer of the first, cached, and no call time"
)]
fn cached_record(world: &mut E2eWorld) {
    let all = records(world);
    let [first, second] = all.as_slice() else {
        panic!("want two records, one per run: {all:?}");
    };
    assert_eq!(first["cached"], false, "{first}");
    assert_eq!(first["answer"], "violation", "{first}");
    assert_eq!(second["piece"], "GetUser", "{second}");
    assert_eq!(second["answer"], first["answer"], "{second}");
    assert_eq!(second["cached"], true, "{second}");
    assert_eq!(second["ms"], Value::Null, "{second}");
}

#[then("no stats file is written")]
fn no_stats_file(world: &mut E2eWorld) {
    assert_eq!(
        stats_files(world),
        Vec::<PathBuf>::new(),
        "{}",
        run_text(world)
    );
}
