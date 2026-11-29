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
//!   only that file holds (a crate, stage or workflow name);
//! - line and quote, planted rows only: the file line the finding points at
//!   and the quote it shows; T02 rows give the piece's first line and no
//!   quote.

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

/// The thirteen start rules of the example settings file, in its order: id
/// and name.
const RULES: [(&str, &str); 13] = [
    ("N01", "Query method with a side effect"),
    ("D01", "Documentation contradicts the code"),
    ("L01", "Error message contradicts the condition"),
    ("L05", "Message names the wrong entity or operation"),
    ("C01", "Swapped arguments of the same type"),
    ("C06", "Copy-paste with an incomplete replacement"),
    ("U02", "Mixed units of measurement"),
    ("S01", "Sensitive data in a log"),
    ("S03", "Missing resource ownership check"),
    ("T02", "Test without meaningful assertions"),
    ("K06", "Dependency version left open"),
    ("K09", "Unsafe Dockerfile"),
    ("K14", "CI step that does not do what it says"),
];

/// The config language of a sample config file, by its name.
fn config_language(file: &str) -> &'static str {
    let name = file.rsplit('/').next().unwrap_or(file);
    if name.starts_with("Dockerfile") {
        return "dockerfile";
    }
    match Path::new(name).extension().and_then(|ext| ext.to_str()) {
        Some("toml") => "toml",
        Some("yml" | "yaml") => "yaml",
        _ => panic!("no config language for the sample {file}"),
    }
}

/// One row of a language folder's manifest.
#[derive(Debug, Clone)]
pub struct Piece {
    planted: bool,
    rule_id: String,
    file: String,
    name: String,
    line: u32,
    quote: String,
}

/// What a start-rules scenario remembers between steps.
#[derive(Debug, Default)]
pub struct StartState {
    language: String,
    pieces: Vec<Piece>,
}

/// One finding of the report: file, line, rule id and quote.
type Found = (String, u32, String, String);

fn rule_name(id: &str) -> &'static str {
    RULES
        .iter()
        .find(|(rule, _)| *rule == id)
        .map_or_else(|| panic!("{id} is not a start rule"), |(_, name)| *name)
}

fn parse_manifest(text: &str) -> Vec<Piece> {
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
            let line_no = cells.get(4).map_or(0, |cell| {
                cell.parse()
                    .unwrap_or_else(|_| panic!("the manifest line {cell:?} is no number"))
            });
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
                quote: cells.get(5).copied().unwrap_or_default().to_owned(),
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
/// Qwen model fences its JSON. A config piece is a whole file from line 1,
/// so its answer names the file line of the violation.
fn violation_answer(piece: &Piece, config: bool) -> String {
    let line = if config { piece.line } else { 1 };
    let answer = serde_json::json!({
        "violation": true,
        "line": line,
        "quote": piece.quote,
        "reason": REASON,
    });
    format!("```json\n{answer}\n```")
}

/// The findings of the last report: the file line above each group, then
/// per finding `line:column [severity] <id> <name>` and the quote below it.
fn findings(world: &E2eWorld) -> Vec<Found> {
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

fn report(world: &E2eWorld) -> String {
    let out = world.output();
    format!("stdout:\n{}\nstderr:\n{}", out.stdout, out.stderr)
}

fn planted(world: &E2eWorld) -> BTreeSet<Found> {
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
    expr = "a git repository holding the sample code of {word}, with one planted violation and one near miss for each of the ten code start rules"
)]
fn samples(world: &mut E2eWorld, language: String) {
    load_samples(world, language);
}

#[given(
    "a git repository holding the sample config files, with one planted violation and one near miss for each of the three config start rules"
)]
fn config_samples(world: &mut E2eWorld) {
    load_samples(world, CONFIG.to_owned());
}

/// Writes the samples of the folder `language` into a new git repository
/// and reads its manifest.
fn load_samples(world: &mut E2eWorld, language: String) {
    let folder = Path::new(SAMPLES).join(&language);
    assert!(
        folder.join(MANIFEST).is_file(),
        "no {language} samples: {} holds no {MANIFEST}",
        folder.display()
    );
    let mut files = Vec::new();
    files_under(&folder, &folder, &mut files);
    init_repo(world);
    for file in files.iter().filter(|f| f.as_os_str() != MANIFEST) {
        let text = fs::read_to_string(folder.join(file)).expect("read a sample file");
        world.write_file(&file.to_string_lossy(), &text);
    }
    let manifest = fs::read_to_string(folder.join(MANIFEST)).expect("read the manifest");
    world.start.pieces = parse_manifest(&manifest);
    world.start.language = language;
}

#[given("the example settings file")]
fn example_settings(world: &mut E2eWorld) {
    world.copy_repo_file(EXAMPLE_SETTINGS, SETTINGS);
    git(world, &["add", "-A"]);
    git(world, &["commit", "-q", "-m", "add the samples"]);
}

#[given(expr = "a settings file that turns on only the rule {word} and names no rule path")]
fn example_with_one_rule(world: &mut E2eWorld, id: String) {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let text = fs::read_to_string(root.join(EXAMPLE_SETTINGS)).expect("read the example file");
    let start_rules = RULES.map(|(rule, _)| rule).join(", ");
    let all_on = format!("  rules: [{start_rules}]\n");
    assert!(text.contains(&all_on), "the example turns on no {all_on:?}");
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
fn stub_planted(world: &mut E2eWorld) {
    let pieces = world.start.pieces.clone();
    let config = world.start.language == CONFIG;
    let stub = stub(world);
    for piece in pieces.iter().filter(|piece| piece.planted) {
        let rule = format!("RULE: {}", rule_name(&piece.rule_id));
        stub.answer_when_all(&[&rule, &piece.name], &violation_answer(piece, config));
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

// ---------------------------------------------------------------- Then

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

#[then(expr = "the model server was not asked with the rule {word}, {word} or {word}")]
fn never_asked_with(world: &mut E2eWorld, first: String, second: String, third: String) {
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
    for id in [first, second, third] {
        let unwanted = format!("RULE: {}", rule_name(&id));
        assert!(
            !chats.iter().any(|r| r.body.contains(&unwanted)),
            "a request with the rule {id}:\n{all}"
        );
    }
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
            let code = format!("CODE TO CHECK ({id})");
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
