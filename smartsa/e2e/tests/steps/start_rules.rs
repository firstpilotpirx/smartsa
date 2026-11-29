//! Steps of the start-rules capability: the invented sample code of one
//! language, the example settings file of the repository, a stub model
//! server scripted per rule and piece, and the report and stub log read back.
//!
//! Each language folder `tests/fixtures/start-rules/<language>/` holds the
//! sample sources at the paths the rules' filters expect, and a manifest
//! `expected.tsv`: one tab-separated row per piece, empty lines and lines
//! that start with `#` skipped:
//!
//! `kind  rule id  file  piece name  [line  quote]`
//!
//! - kind: `planted` (a violation of the rule) or `near` (a near miss);
//! - file: the path from the language folder's root;
//! - piece name: the method name; it is unique in the folder, no other
//!   piece's code holds it, and no example of the rule's prompt holds it;
//!   in the `config` folder, whose pieces are whole files, a marker text that
//!   only that file holds (a workflow or application name);
//! - line and quote, planted rows only: the file line the finding points at
//!   and the quote it shows;
//! - pair file and pair name, rows of the two-file rule T17 only (the
//!   folders under `two-file/`): the path and name of the tested method.

use std::collections::BTreeSet;
use std::fs;
use std::path::{Path, PathBuf};

use cucumber::{given, then, when};

use super::code_pieces::{git, init_repo};
use super::rule_check::stub;
use super::world::E2eWorld;

const SAMPLES: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/fixtures/start-rules");
const MANIFEST: &str = "expected.tsv";
const SETTINGS: &str = "smartsa.yaml";
const EXAMPLE_SETTINGS: &str = "docs/smartsa.example.yaml";
const MODEL: &str = "qwen2.5-coder-14b-instruct-mlx";
const REASON: &str = "the planted piece breaks the rule";

/// The folder of the sample config files.
const CONFIG: &str = "config";

/// The folder of the samples of the two-file rule T17, one subfolder per
/// language.
const TWO_FILE: &str = "two-file";

/// The X01 samples: per language folder `before/` and `after/` hold the
/// sample sources before and after the last commit, and `expected.tsv` the
/// planted method (kind `planted`) and the other changed method (kind `near`).
const X01_SAMPLES: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/fixtures/diff-rules");

/// The message of the X01 samples' last commit: it names only the change
/// of the second method.
const X01_MESSAGE: &str = "Fix the typo in the refund note";

/// The start rules and the Java base rules these scenarios use: id and name.
pub(super) const RULES: [(&str, &str); 35] = [
    ("N01", "Query method with a side effect"),
    ("N03", "Boolean-named method that throws"),
    ("N04", "Method name hides what it does"),
    ("N06", "Name states what its value contradicts"),
    ("N12", "Local variable reused with another meaning"),
    ("N14", "Compound name with a missing part"),
    ("N13", "Class name does not match its role"),
    ("N09", "Operation paired with a wrong opposite"),
    ("N19", "Class role does not fit its package"),
    ("D01", "Documentation contradicts the code"),
    ("L05", "Message names the wrong entity or operation"),
    ("L06", "Exception type or HTTP status names another cause"),
    ("C01", "Swapped arguments of the same type"),
    ("C06", "Copy-paste with an incomplete replacement"),
    ("E03", "Catch hides a real failure"),
    ("U02", "Mixed units of measurement"),
    ("U03", "Money in a floating-point type or without currency"),
    ("S01", "Sensitive data in a log"),
    ("S03", "Missing resource ownership check"),
    (
        "S10",
        "Sign-in answers differ for unknown user and wrong password",
    ),
    ("P08", "Event sent or done flag set before the work ends"),
    ("P03", "Repository or HTTP call inside a loop"),
    ("J12", "Repository method name contradicts its query"),
    (
        "J13",
        "Mapping or transaction annotation contradicts the method",
    ),
    ("J16", "Value default hides a required setting"),
    ("T01", "Test name says another behavior than it checks"),
    ("DD04", "Entity state changed by public setters"),
    ("DD01", "Entity logic in a service method"),
    ("DD03", "Entity invariant checked outside the entity"),
    ("T17", "Test does not check its method's result"),
    ("K14", "CI step that does not do what it says"),
    ("K01", "Config value does not match its key"),
    ("X01", "The commit message does not match the change"),
    ("X05", "Changed method kept a name that no longer fits"),
    ("X08", "Removed guard not explained by the message"),
];

/// The removed start rules: no built-in rule has their id.
const REMOVED: [&str; 4] = ["L01", "T02", "K06", "K09"];

/// The config language of a sample config file, by its name.
pub(super) fn config_language(file: &str) -> &'static str {
    match Path::new(file).extension().and_then(|ext| ext.to_str()) {
        Some("yml" | "yaml") => "yaml",
        _ => panic!("no config language for the sample {file}"),
    }
}

/// One row of a language folder's manifest.
#[derive(Debug, Clone)]
pub struct Piece {
    pub(super) planted: bool,
    pub(super) rule_id: String,
    pub(super) file: String,
    pub(super) name: String,
    pub(super) line: u32,
    pub(super) quote: String,
    /// The tested method's file and name; empty for a one-piece rule.
    pub(super) pair_file: String,
    pub(super) pair_name: String,
}

/// What a start-rules scenario remembers between steps.
#[derive(Debug, Default)]
pub struct StartState {
    pub(super) language: String,
    pub(super) pieces: Vec<Piece>,
}

/// One finding of the report: file, line, rule id and quote.
pub(super) type Found = (String, u32, String, String);

pub(super) fn rule_name(id: &str) -> &'static str {
    RULES
        .iter()
        .find(|(rule, _)| *rule == id)
        .map_or_else(|| panic!("{id} is not a start rule"), |(_, name)| *name)
}

pub(super) fn parse_manifest(text: &str) -> Vec<Piece> {
    text.lines()
        .filter(|line| !line.trim().is_empty() && !line.starts_with('#'))
        .map(|line| {
            let cells: Vec<&str> = line.split('\t').collect();
            assert!(cells.len() >= 4, "a short manifest row {line:?}");
            let planted = match cells[0] {
                "planted" => true,
                "near" => false,
                other => panic!("the manifest kind {other:?} is neither planted nor near"),
            };
            rule_name(cells[1]);
            let line_no = cells
                .get(4)
                .filter(|cell| !cell.is_empty())
                .map_or(0, |cell| {
                    cell.parse()
                        .unwrap_or_else(|_| panic!("the manifest line {cell:?} is no number"))
                });
            let cell = |at: usize| cells.get(at).copied().unwrap_or_default().to_owned();
            assert!(
                !planted || line_no > 0,
                "a planted row with no line: {line:?}"
            );
            Piece {
                planted,
                rule_id: cells[1].to_owned(),
                file: cells[2].to_owned(),
                name: cells[3].to_owned(),
                line: line_no,
                quote: cell(5),
                pair_file: cell(6),
                pair_name: cell(7),
            }
        })
        .collect()
}

/// Every file under `dir`, as paths relative to `root`.
fn files_under(root: &Path, dir: &Path, found: &mut Vec<PathBuf>) {
    for entry in fs::read_dir(dir).expect("read a sample folder") {
        let path = entry.expect("a sample folder entry").path();
        if path.is_dir() {
            files_under(root, &path, found);
        } else {
            let relative = path.strip_prefix(root).expect("a path in the folder");
            found.push(relative.to_path_buf());
        }
    }
}

/// The answer of the stub for a planted piece, fenced the way the local
/// Qwen model fences its JSON. The answer names the file line of the
/// violation.
pub(super) fn violation_answer(piece: &Piece) -> String {
    let answer = serde_json::json!({
        "violation": true,
        "line": piece.line,
        "quote": piece.quote,
        "reason": REASON,
    });
    format!("```json\n{answer}\n```")
}

/// The findings of the last report: the file line above each group, then
/// per finding `line:column [severity] <id> <name>` and the quote below it.
pub(super) fn findings(world: &E2eWorld) -> Vec<Found> {
    let stdout = &world.output().stdout;
    let lines: Vec<&str> = stdout
        .lines()
        .skip(1)
        .take_while(|line| !line.starts_with('─'))
        .collect();
    let mut file = String::new();
    let mut found = Vec::new();
    for (at, line) in lines.iter().enumerate() {
        if line.is_empty() {
            continue;
        }
        if !line.starts_with(' ') {
            (*line).clone_into(&mut file);
            continue;
        }
        let parts: Vec<&str> = line.split_whitespace().collect();
        let Some((line_no, _column)) = parts.first().and_then(|p| p.split_once(':')) else {
            continue;
        };
        let Ok(line_no) = line_no.parse::<u32>() else {
            continue;
        };
        let rule_id = parts.get(2).copied().unwrap_or_default().to_owned();
        let quote = lines.get(at + 1).map_or("", |l| l.trim()).to_owned();
        found.push((file.clone(), line_no, rule_id, quote));
    }
    found
}

pub(super) fn report(world: &E2eWorld) -> String {
    let out = world.output();
    format!("stdout:\n{}\nstderr:\n{}", out.stdout, out.stderr)
}

pub(super) fn planted(world: &E2eWorld) -> BTreeSet<Found> {
    world
        .start
        .pieces
        .iter()
        .filter(|piece| piece.planted)
        .map(|piece| {
            (
                piece.file.clone(),
                piece.line,
                piece.rule_id.clone(),
                piece.quote.clone(),
            )
        })
        .collect()
}

// ---------------------------------------------------------------- Given

#[given(
    expr = "a git repository holding the sample code of {word}, with one planted violation and one near miss for each of the eight five-language code start rules"
)]
fn samples(world: &mut E2eWorld, language: String) {
    load_samples(world, language);
}

#[given(
    "a git repository holding the sample config files, with planted violations and near misses for each of the two config start rules"
)]
fn config_samples(world: &mut E2eWorld) {
    load_samples(world, CONFIG.to_owned());
}

/// Writes the samples of the folder `language` into a new git repository
/// and reads its manifest.
fn load_samples(world: &mut E2eWorld, language: String) {
    let folder = Path::new(SAMPLES).join(&language);
    load_folder(world, &folder, language);
}

/// Writes the samples of `folder` into a new git repository and reads its
/// manifest; `language` names the samples' language or `config`.
pub(super) fn load_folder(world: &mut E2eWorld, folder: &Path, language: String) {
    assert!(
        folder.join(MANIFEST).is_file(),
        "no {language} samples: {} holds no {MANIFEST}",
        folder.display()
    );
    let mut files = Vec::new();
    files_under(folder, folder, &mut files);
    init_repo(world);
    for file in files.iter().filter(|f| f.as_os_str() != MANIFEST) {
        let text = fs::read_to_string(folder.join(file)).expect("read a sample file");
        world.write_file(&file.to_string_lossy(), &text);
    }
    let manifest = fs::read_to_string(folder.join(MANIFEST)).expect("read the manifest");
    world.start.pieces = parse_manifest(&manifest);
    world.start.language = language;
}

#[given(
    expr = "a git repository holding, for {word}, a source file, a planted test that does not check its method's result and a near miss that checks it"
)]
fn two_file_samples(world: &mut E2eWorld, language: String) {
    load_samples(world, format!("{TWO_FILE}/{language}"));
    world.start.language = language;
}

#[given(expr = "a settings file that turns on the rule {word}")]
fn settings_with_rule(world: &mut E2eWorld, id: String) {
    example_with_one_rule(world, id);
}

#[given("a stub model server that reports a violation only for the planted test")]
fn stub_planted_test(world: &mut E2eWorld) {
    stub_planted(world);
}

#[given(expr = "a git repository holding the X01 sample code of {word}")]
fn x01_samples(world: &mut E2eWorld, language: String) {
    let folder = Path::new(X01_SAMPLES).join(&language);
    let manifest = fs::read_to_string(folder.join(MANIFEST))
        .unwrap_or_else(|_| panic!("no X01 samples of {language} in {}", folder.display()));
    init_repo(world);
    write_tree(world, &folder.join("before"));
    world.start.pieces = parse_manifest(&manifest);
    world.start.language = language;
}

/// Writes every file under `dir` into the repository at its path from `dir`.
pub(super) fn write_tree(world: &E2eWorld, dir: &Path) {
    let mut files = Vec::new();
    files_under(dir, dir, &mut files);
    for file in files {
        let text = fs::read_to_string(dir.join(&file)).expect("read a sample file");
        world.write_file(&file.to_string_lossy(), &text);
    }
}

fn x01_folder(world: &E2eWorld) -> PathBuf {
    Path::new(X01_SAMPLES).join(&world.start.language)
}

#[given(
    "a last commit that changes the behavior of one method and one more method, with a message that names only the second change"
)]
fn x01_last_commit(world: &mut E2eWorld) {
    let after = x01_folder(world).join("after");
    write_tree(world, &after);
    git(world, &["add", "-A"]);
    git(world, &["commit", "-q", "-m", X01_MESSAGE]);
}

#[given("an uncommitted change to one method of the X01 sample code")]
fn x01_uncommitted(world: &mut E2eWorld) {
    let folder = x01_folder(world);
    let planted = world
        .start
        .pieces
        .iter()
        .find(|piece| piece.planted)
        .expect("a planted X01 piece")
        .clone();
    let before = fs::read_to_string(folder.join("before").join(&planted.file))
        .expect("read the sample before");
    let after = fs::read_to_string(folder.join("after").join(&planted.file))
        .expect("read the sample after");
    let at = usize::try_from(planted.line).expect("a line") - 1;
    let new_line = after.lines().nth(at).expect("the planted line after");
    let mut lines: Vec<&str> = before.lines().collect();
    lines[at] = new_line;
    world.write_file(&planted.file, &format!("{}\n", lines.join("\n")));
}

#[given("a stub model server that reports a violation only for the first method with the rule X01")]
fn x01_stub(world: &mut E2eWorld) {
    stub_planted(world);
}

#[given("the example settings file")]
fn example_settings(world: &mut E2eWorld) {
    world.copy_repo_file(EXAMPLE_SETTINGS, SETTINGS);
    git(world, &["add", "-A"]);
    git(world, &["commit", "-q", "-m", "add the samples"]);
}

#[given(expr = "a settings file that turns on only the rule {word} and names no rule path")]
pub(super) fn example_with_one_rule(world: &mut E2eWorld, id: String) {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let text = fs::read_to_string(root.join(EXAMPLE_SETTINGS)).expect("read the example file");
    let all_on = text
        .lines()
        .find(|line| line.starts_with("  rules: ["))
        .map(|line| format!("{line}\n"))
        .expect("the example turns on no rules");
    for (rule, _) in RULES {
        assert!(all_on.contains(rule), "the example does not turn on {rule}");
    }
    assert!(
        text.contains("  rule_paths: []\n"),
        "the example names a rule path"
    );
    world.write_file(
        SETTINGS,
        &text.replacen(&all_on, &format!("  rules: [{id}]\n"), 1),
    );
    git(world, &["add", "-A"]);
    git(world, &["commit", "-q", "-m", "add the samples"]);
}

#[given(
    regex = r"^a stub model server that reports a violation only for each planted (?:piece|file) with its own rule$"
)]
pub(super) fn stub_planted(world: &mut E2eWorld) {
    let pieces = world.start.pieces.clone();
    let stub = stub(world);
    for piece in pieces.iter().filter(|piece| piece.planted) {
        let rule = format!("RULE: {}", rule_name(&piece.rule_id));
        stub.answer_when_all(&[&rule, &piece.name], &violation_answer(piece));
    }
}

#[given("a stub model server")]
fn plain_stub(world: &mut E2eWorld) {
    stub(world);
}

// ---------------------------------------------------------------- When

#[when("smartsa checks every file")]
fn checks_every_file(world: &mut E2eWorld) {
    world.set_env("SMARTSA_MODEL", MODEL);
    world.run(&["--all".to_owned(), "--no-cache".to_owned()]);
}

#[when(expr = "the user asks to run only the rule {word}")]
fn run_only_rule(world: &mut E2eWorld, id: String) {
    world.run(&["--rule".to_owned(), id]);
}

// ---------------------------------------------------------------- Then

#[then(expr = "the error output names the rule {word} and lists the available rule ids")]
fn unknown_rule_named(world: &mut E2eWorld, id: String) {
    let stderr = &world.output().stderr;
    assert!(
        stderr.contains(&format!("unknown rule or prefix {id}")),
        "the error names no {id}:\n{stderr}"
    );
    let listed: Vec<&str> = stderr
        .split_once("use one of: ")
        .map(|(_, rest)| rest.lines().next().unwrap_or_default())
        .expect("the error lists no available rule ids")
        .split(", ")
        .collect();
    for (rule, _) in RULES {
        assert!(listed.contains(&rule), "{rule} is not listed: {listed:?}");
    }
    for removed in REMOVED {
        assert!(
            !listed.contains(&removed),
            "{removed} is listed: {listed:?}"
        );
    }
}

#[then(
    "the report lists one finding per planted violation, with its rule id, file, line and quote"
)]
fn planted_reported(world: &mut E2eWorld) {
    let all = report(world);
    let found: BTreeSet<Found> = findings(world).into_iter().collect();
    let expected = planted(world);
    let missing: Vec<&Found> = expected.difference(&found).collect();
    assert!(
        missing.is_empty(),
        "planted violations not reported: {missing:#?}\n{all}"
    );
}

#[then("the report lists no other finding")]
fn nothing_else(world: &mut E2eWorld) {
    let all = report(world);
    let expected = planted(world);
    let found = findings(world);
    let extra: Vec<&Found> = found.iter().filter(|f| !expected.contains(*f)).collect();
    assert!(extra.is_empty(), "findings not planted: {extra:#?}\n{all}");
    assert_eq!(
        found.len(),
        expected.len(),
        "one finding per planted violation:\n{all}"
    );
}

#[then(expr = "the model server was asked only with the rule {word}")]
fn asked_only_with(world: &mut E2eWorld, id: String) {
    let all = report(world);
    let chats = world
        .llm
        .as_ref()
        .expect("the scenario started a stub model server")
        .chat_requests();
    assert!(
        !chats.is_empty(),
        "the model server was never asked:\n{all}"
    );
    let wanted = format!("RULE: {}", rule_name(&id));
    for request in &chats {
        assert!(
            request.body.contains(&wanted),
            "a request without {wanted:?}:\n{}\n{all}",
            request.body
        );
        for (other, name) in RULES.iter().filter(|(rule, _)| *rule != id) {
            assert!(
                !request.body.contains(&format!("RULE: {name}")),
                "a request with the rule {other}:\n{all}"
            );
        }
    }
}

#[then(expr = "the model server was not asked with the rule {word} or {word}")]
fn never_asked_with(world: &mut E2eWorld, first: String, second: String) {
    let all = report(world);
    let chats = world
        .llm
        .as_ref()
        .expect("the scenario started a stub model server")
        .chat_requests();
    assert!(
        !chats.is_empty(),
        "the model server was never asked:\n{all}"
    );
    for id in [first, second] {
        let unwanted = format!("RULE: {}", rule_name(&id));
        assert!(
            !chats.iter().any(|r| r.body.contains(&unwanted)),
            "a request with the rule {id}:\n{all}"
        );
    }
}

#[then("the model server was asked about both methods with the rule X01 and the commit message")]
fn x01_asked_about_both(world: &mut E2eWorld) {
    let all = report(world);
    let chats = world
        .llm
        .as_ref()
        .expect("the scenario started a stub model server")
        .chat_requests();
    let rule = format!("RULE: {}", rule_name("X01"));
    let missing: Vec<&str> = world
        .start
        .pieces
        .iter()
        .filter(|piece| {
            !chats.iter().any(|r| {
                r.body.contains(&rule)
                    && r.body.contains(&piece.name)
                    && r.body.contains(X01_MESSAGE)
            })
        })
        .map(|piece| piece.name.as_str())
        .collect();
    assert!(
        missing.is_empty(),
        "methods never asked with X01 and the message ({} requests): {missing:?}\n{all}",
        chats.len()
    );
}

#[then("the report lists one X01 finding, a warning, with the first method's file, line and quote")]
fn x01_one_finding(world: &mut E2eWorld) {
    let all = report(world);
    let found: BTreeSet<Found> = findings(world)
        .into_iter()
        .filter(|(_, _, rule, _)| rule == "X01")
        .collect();
    assert_eq!(found, planted(world), "the X01 findings:\n{all}");
    let not_warning: Vec<&str> = world
        .output()
        .stdout
        .lines()
        .filter(|line| line.contains(" X01 ") && !line.contains("[warn]"))
        .collect();
    assert!(
        not_warning.is_empty(),
        "X01 findings that are not warnings: {not_warning:?}\n{all}"
    );
}

#[then("the model server was not asked with the rule X01")]
fn x01_never_asked(world: &mut E2eWorld) {
    let all = report(world);
    assert_ne!(world.output().code, Some(2), "the run failed:\n{all}");
    let unwanted = format!("RULE: {}", rule_name("X01"));
    let chats = world
        .llm
        .as_ref()
        .expect("the scenario started a stub model server")
        .chat_requests();
    assert!(
        !chats.iter().any(|r| r.body.contains(&unwanted)),
        "a request with the rule X01:\n{all}"
    );
}

#[then(
    regex = r"^the model server was asked about each planted (?:piece|file) and each near miss with its rule and its (?:config )?language$"
)]
fn asked_about_each(world: &mut E2eWorld) {
    let all = report(world);
    let chats = world
        .llm
        .as_ref()
        .expect("the scenario started a stub model server")
        .chat_requests();
    let language = world.start.language.clone();
    let missing: Vec<String> = world
        .start
        .pieces
        .iter()
        .filter(|piece| {
            let id = if language == CONFIG {
                config_language(&piece.file)
            } else {
                language.as_str()
            };
            let code = format!("CODE TO CHECK ({id}, ");
            let rule = format!("RULE: {}", rule_name(&piece.rule_id));
            !chats.iter().any(|r| {
                r.body.contains(&rule) && r.body.contains(&code) && r.body.contains(&piece.name)
            })
        })
        .map(|piece| format!("{} {} ({})", piece.rule_id, piece.name, piece.file))
        .collect();
    assert!(
        missing.is_empty(),
        "pieces never asked with their rule and language ({} requests): {missing:#?}\n{all}",
        chats.len()
    );
}

#[then(
    expr = "the report lists one finding of {word} at the planted test, with its quote and the tested method's path"
)]
fn planted_test_reported(world: &mut E2eWorld, id: String) {
    let all = report(world);
    let found: BTreeSet<Found> = findings(world).into_iter().collect();
    let expected = planted(world);
    assert_eq!(expected.len(), 1, "one planted test in the manifest");
    assert!(
        expected.iter().all(|f| f.2 == id),
        "the planted row is not of {id}"
    );
    let missing: Vec<&Found> = expected.difference(&found).collect();
    assert!(
        missing.is_empty(),
        "planted test not reported: {missing:#?}\n{all}"
    );
    let piece = world
        .start
        .pieces
        .iter()
        .find(|piece| piece.planted)
        .expect("a planted row");
    let pair_line = format!("↔ {}:", piece.pair_file);
    let shown = world.output().stdout.lines().any(|line| {
        let line = line.trim();
        line.starts_with(&pair_line) && line.ends_with(&format!("  {}", piece.pair_name))
    });
    assert!(
        shown,
        "no pair line {pair_line}<line>  {}:\n{all}",
        piece.pair_name
    );
}

/// The numbered code line that defines the method `name` in the pair file
/// `path`, as it stands in the JSON body of a chat request: `<n> | <line>`.
fn numbered_definition(world: &E2eWorld, path: &str, name: &str) -> String {
    let text = fs::read_to_string(world.path().join(path)).expect("read the pair file");
    let call = format!("{name}(");
    let (at, line) = text
        .lines()
        .enumerate()
        .find(|(_, line)| line.contains(&call) && !line.trim_start().starts_with("//"))
        .unwrap_or_else(|| panic!("{path} defines no {name}"));
    let numbered = format!("{} | {line}", at + 1);
    let json = serde_json::to_string(&numbered).expect("a string is JSON");
    json.trim_matches('"').to_owned()
}

#[then(
    "the model server was asked about the planted test and the near miss, each with the code of its tested method"
)]
fn tests_asked_with_pair(world: &mut E2eWorld) {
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
            let rule = format!("RULE: {}", rule_name(&piece.rule_id));
            let pair = format!("THE TESTED METHOD ({}, lines ", piece.pair_file);
            let code = numbered_definition(world, &piece.pair_file, &piece.pair_name);
            !chats.iter().any(|r| {
                r.body.contains(&rule)
                    && r.body.contains(&piece.name)
                    && r.body
                        .split_once(&pair)
                        .is_some_and(|(_, rest)| rest.contains(&code))
            })
        })
        .map(|piece| format!("{} {} ({})", piece.rule_id, piece.name, piece.file))
        .collect();
    assert!(
        missing.is_empty(),
        "tests never asked with their tested method ({} requests): {missing:#?}\n{all}",
        chats.len()
    );
}
