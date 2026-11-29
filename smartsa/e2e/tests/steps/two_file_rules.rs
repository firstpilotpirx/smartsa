//! Steps of two-file rules: a temp git repository with an invented test file
//! and its source file per language, the invented two-file rule P02 for all
//! five languages, and the dry run listing, error stream and stub log read
//! back.

use std::fs;
use std::path::{Path, PathBuf};

use cucumber::{given, then, when};

use super::code_pieces::{git, init_repo, write_settings_and_rules};
use super::world::E2eWorld;

const SAMPLES: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/fixtures/two-file-rules");
const RULE_FIXTURE: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/fixtures/rules/P02.yaml");
const RULE_ID: &str = "P02";

/// A test of the samples and the pair the dry run must show for it.
struct Expected {
    test_file: &'static str,
    test_name: &'static str,
    pair_file: &'static str,
    pair_range: &'static str,
    pair_name: &'static str,
}

/// The test of each language's samples and its tested method.
const EXPECTED: [Expected; 5] = [
    Expected {
        test_file: "src/test/java/shop/CartTest.java",
        test_name: "addItemCountsItems",
        pair_file: "src/main/java/shop/Cart.java",
        pair_range: "6-9",
        pair_name: "addItem",
    },
    Expected {
        test_file: "billing/invoice_test.go",
        test_name: "TestTotalAddsTax",
        pair_file: "billing/invoice.go",
        pair_range: "8-10",
        pair_name: "Total",
    },
    Expected {
        test_file: "calc/tests/test_rates.py",
        test_name: "test_gross_price_adds_rate",
        pair_file: "calc/rates.py",
        pair_range: "5-6",
        pair_name: "gross_price",
    },
    Expected {
        test_file: "web/price.test.ts",
        test_name: "takes the percent off",
        pair_file: "web/price.ts",
        pair_range: "1-3",
        pair_name: "discount",
    },
    Expected {
        test_file: "src/money.rs",
        test_name: "add_cents_sums",
        pair_file: "src/money.rs",
        pair_range: "1-3",
        pair_name: "add_cents",
    },
];

const GO: usize = 1;

/// A Go test whose source file does not exist.
const ORPHAN_FILE: &str = "report/csv_test.go";
const ORPHAN_NAME: &str = "TestWriteHeader";
const ORPHAN_LINE: u32 = 5;
const ORPHAN_TEXT: &str = "package report\n\nimport \"testing\"\n\nfunc TestWriteHeader(t *testing.T) {\n\tw := NewWriter()\n\tw.WriteHeader()\n}\n";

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

/// Writes the samples whose paths `keep` accepts into the scenario folder.
fn is_go(name: &str) -> bool {
    Path::new(name)
        .extension()
        .is_some_and(|ext| ext.eq_ignore_ascii_case("go"))
}

fn write_samples(world: &E2eWorld, keep: fn(&str) -> bool) {
    let root = Path::new(SAMPLES);
    let mut files = Vec::new();
    files_under(root, root, &mut files);
    for file in files {
        let name = file.to_string_lossy().replace('\\', "/");
        if keep(&name) {
            let text = fs::read_to_string(root.join(&file)).expect("read a sample file");
            world.write_file(&name, &text);
        }
    }
}

fn commit(world: &E2eWorld, message: &str) {
    git(world, &["add", "-A"]);
    git(world, &["commit", "-q", "-m", message]);
}

fn run_text(world: &E2eWorld) -> String {
    let out = world.output();
    format!("stdout:\n{}\nstderr:\n{}", out.stdout, out.stderr)
}

/// Asserts that the listing line of the test is followed by its pair line.
fn assert_paired(world: &E2eWorld, expected: &Expected) {
    let all = run_text(world);
    let lines: Vec<&str> = world.output().stdout.lines().collect();
    let file_at = lines
        .iter()
        .position(|line| *line == expected.test_file)
        .unwrap_or_else(|| panic!("no file line {}:\n{all}", expected.test_file));
    let test_at = lines
        .iter()
        .enumerate()
        .skip(file_at + 1)
        .take_while(|(_, line)| line.starts_with(' '))
        .find(|(_, line)| {
            line.contains(&format!(" {} ", expected.test_name)) && line.contains(RULE_ID)
        })
        .map_or_else(
            || panic!("no line of the test {}:\n{all}", expected.test_name),
            |(at, _)| at,
        );
    let pair_line = lines.get(test_at + 1).copied().unwrap_or_default().trim();
    let wanted = format!(
        "↳ pair {}  {}  {}",
        expected.pair_file, expected.pair_range, expected.pair_name
    );
    assert_eq!(
        pair_line, wanted,
        "the pair line of {}:\n{all}",
        expected.test_name
    );
}

// ---------------------------------------------------------------- Given

#[given(
    "a git repository with a test file and its source file for each of the five languages, named by the conventions of that language"
)]
fn five_language_samples(world: &mut E2eWorld) {
    init_repo(world);
    write_samples(world, |_| true);
    commit(world, "add the samples");
}

#[given(
    regex = r"^a two-file rule for (?:all five languages that fits each test method|Go that fits its test)$"
)]
fn two_file_rule(world: &mut E2eWorld) {
    let text = fs::read_to_string(RULE_FIXTURE).expect("read the rule P02");
    world.code.fixture_rules.push((RULE_ID.to_owned(), text));
}

#[given("a git repository whose last commit changes only a Go test file")]
fn changed_go_test(world: &mut E2eWorld) {
    init_repo(world);
    write_samples(world, is_go);
    commit(world, "add the Go samples");
    let test = EXPECTED[GO].test_file;
    let source = fs::read_to_string(world.path().join(test)).expect("read the Go test");
    assert!(source.contains("t.Log(\"ok\")"), "the Go test logs no ok");
    world.write_file(
        test,
        &source.replacen("t.Log(\"ok\")", "t.Log(\"done\")", 1),
    );
    commit(world, "change the Go test");
}

#[given("a git repository with a Go test file and no Go file of the same name")]
fn orphan_go_test(world: &mut E2eWorld) {
    init_repo(world);
    write_samples(world, is_go);
    world.write_file(ORPHAN_FILE, ORPHAN_TEXT);
    commit(world, "add the Go samples and a test with no source");
}

// ---------------------------------------------------------------- When

#[when("smartsa checks every file in verbose mode")]
fn check_verbose(world: &mut E2eWorld) {
    write_settings_and_rules(world);
    world.set_env("SMARTSA_MODEL", super::stub_llm::STUB_MODELS[0]);
    world.run(&[
        "--all".to_owned(),
        "--no-cache".to_owned(),
        "--verbose".to_owned(),
    ]);
}

// ---------------------------------------------------------------- Then

#[then("each test method is listed with the method of the source file of its language as its pair")]
fn each_language_paired(world: &mut E2eWorld) {
    for expected in &EXPECTED {
        assert_paired(world, expected);
    }
}

#[then("the test is listed with its tested method from the unchanged source file as its pair")]
fn go_test_paired(world: &mut E2eWorld) {
    let all = run_text(world);
    assert!(
        !world
            .output()
            .stdout
            .lines()
            .any(|line| line == EXPECTED[GO].pair_file),
        "the unchanged source file is listed as changed:\n{all}"
    );
    assert_paired(world, &EXPECTED[GO]);
}

#[then(
    "the error output notes the rule id, the test's file, line and name and that no pair file was found"
)]
fn notes_missing_pair(world: &mut E2eWorld) {
    let all = run_text(world);
    let note =
        format!("note: {RULE_ID} skipped {ORPHAN_FILE}:{ORPHAN_LINE} {ORPHAN_NAME}: no pair file");
    assert!(
        world.output().stderr.lines().any(|line| line == note),
        "no line {note:?}:\n{all}"
    );
}

#[then("the model server was not asked about the test")]
fn not_asked_about_orphan(world: &mut E2eWorld) {
    let all = run_text(world);
    let chats = world
        .llm
        .as_ref()
        .expect("the scenario started a stub model server")
        .chat_requests();
    assert!(
        chats
            .iter()
            .any(|r| r.body.contains(EXPECTED[GO].test_name)),
        "the paired Go test never reached the model:\n{all}"
    );
    assert!(
        !chats.iter().any(|r| r.body.contains(ORPHAN_NAME)),
        "the model was asked about {ORPHAN_NAME}:\n{all}"
    );
}
