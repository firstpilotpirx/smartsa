//! Steps of the rule-check capability: a temp git repository with a planted
//! Java method, a stub OpenAI-compatible model server, and the text report
//! read back from the output.

use std::net::TcpListener;

use cucumber::{given, then, when};

use super::code_pieces::{git, init_repo};
use super::stub_llm::StubLlm;
use super::world::E2eWorld;

const SETTINGS: &str = "smartsa.yaml";
const JAVA_FILE: &str = "src/Shop.java";
const MODEL: &str = "qwen2.5-coder-14b-instruct-mlx";
const BREAKING: &str = "isValid";
const QUOTE: &str = "counter = 0;";
const REASON: &str = "the name promises a check, but the method also resets the counter";
const RULE_ID: &str = "Q01";
const RULE_PATH: &str = ".smartsa/rules";
const RULE_NAME: &str = "Query method with a side effect";
const CACHE_FILE: &str = ".smartsa/cache/verdicts.sqlite";

/// The class on the base branch: one field, no method.
const CLASS_BEFORE: &str = "public class Shop {\n    private int counter;\n}\n";

/// The class on the branch: a query method that resets the counter (lines
/// 4-7, the quote at 5:9) and a method that breaks nothing.
const CLASS_AFTER: &str = "public class Shop {\n    private int counter;\n\n    public boolean isValid() {\n        counter = 0;\n        return counter == 0;\n    }\n\n    public int total() {\n        int value = 1;\n        return value;\n    }\n}\n";

/// What a rule-check scenario remembers between runs.
#[derive(Debug, Default)]
pub struct CheckState {
    /// Requests the stub had received when the last remembered run ended.
    requests_before: usize,
    /// The finding lines of the remembered run.
    findings_before: Vec<String>,
}

fn settings_text() -> String {
    format!(
        "# Invented test settings: no secrets.\nsettings:\n  model: {MODEL}\n  temperature: 0\n  lines: {{min: 1, max: 500}}\n  rule_paths: [{RULE_PATH}]\n  rules: [{RULE_ID}]\n\nprompt_template: |\n  RULE: {{name}}\n  {{question}}\n  Violation if:\n  {{violation_if}}\n  Not a violation:\n  {{not_violation}}\n  {{examples}}\n  CODE ({{language}}):\n  {{code}}\n  Answer with JSON only: {{\"violation\": true|false, \"line\": 1, \"quote\": \"\", \"reason\": \"\"}}\n"
    )
}

fn rule_text() -> String {
    format!(
        "# An invented rule of the tests.\nid: {RULE_ID}\nname: {RULE_NAME}\nseverity: error\nscope: method\nlines: null\nvotes: 1\nquote_required: true\ncallee_signatures: false\nneeds_message: false\nreport_unchanged_lines: false\npair: null\nprompt:\n  question: Does a method named like a query change state?\n  violation_if:\n    - the method writes a field\n  not_violation:\n    - the method only reads\nlanguage_sets:\n  - languages: [java]\n    paths: null\n    name_regex: null\n    body_regex: null\n    skip_if_regex: null\n    pair_paths: null\n    examples: []\n"
    )
}

/// Writes the settings file and the rule file of the scenario.
fn write_settings(world: &E2eWorld) {
    world.write_file(SETTINGS, &settings_text());
    world.write_file(&format!("{RULE_PATH}/{RULE_ID}.yaml"), &rule_text());
}

/// The answer the stub gives for the breaking method, fenced the way the
/// local Qwen model fences its JSON.
fn violation_answer() -> String {
    format!(
        "```json\n{{\"violation\": true, \"line\": 2, \"quote\": \"{QUOTE}\", \"reason\": \"{REASON}\"}}\n```"
    )
}

fn commit_all(world: &E2eWorld, message: &str) {
    git(world, &["add", "-A"]);
    git(world, &["commit", "-q", "-m", message]);
}

fn base_repo(world: &E2eWorld) {
    init_repo(world);
    world.write_file(JAVA_FILE, CLASS_BEFORE);
    commit_all(world, "add the shop");
}

/// The stub of the scenario, started on first use and named by the run's
/// `SMARTSA_LLM_URL`.
pub fn stub(world: &mut E2eWorld) -> &StubLlm {
    if world.llm.is_none() {
        let stub = StubLlm::start();
        world.set_env("SMARTSA_LLM_URL", &stub.url());
        world.llm = Some(stub);
    }
    world.llm.as_ref().expect("the stub was started")
}

fn started_stub(world: &E2eWorld) -> &StubLlm {
    world
        .llm
        .as_ref()
        .expect("the scenario started a stub model server")
}

/// The finding lines of the last report: every indented line before the
/// separator.
fn finding_lines(world: &E2eWorld) -> Vec<String> {
    world
        .output()
        .stdout
        .lines()
        .take_while(|line| !line.starts_with('─'))
        .filter(|line| line.starts_with("  "))
        .map(str::to_owned)
        .collect()
}

fn report(world: &E2eWorld) -> String {
    let out = world.output();
    format!("stdout:\n{}\nstderr:\n{}", out.stdout, out.stderr)
}

// ---------------------------------------------------------------- Given

#[given(
    "a git repository with a branch that adds a method breaking a rule and a method that does not"
)]
fn planted_branch(world: &mut E2eWorld) {
    base_repo(world);
    git(world, &["checkout", "-q", "-b", "feature"]);
    world.write_file(JAVA_FILE, CLASS_AFTER);
    commit_all(world, "add two methods");
    write_settings(world);
}

/// The class on the base branch of the unchanged-name-line scenario: the
/// query method `isValid`, its name line at line 4.
const NAMED_BEFORE: &str = "public class Shop {\n    private int counter;\n\n    public boolean isValid() {\n        return counter == 0;\n    }\n}\n";
/// The class on the branch: only the body of `isValid` changed (line 5).
const NAMED_AFTER: &str = "public class Shop {\n    private int counter;\n\n    public boolean isValid() {\n        counter = 0;\n        return counter == 0;\n    }\n}\n";
/// The unchanged name line the stub quotes, at 4:5.
const NAME_LINE: &str = "public boolean isValid() {";

#[given(
    "a git repository with a branch that changes the body of a Java method and not its name line"
)]
fn body_changed_branch(world: &mut E2eWorld) {
    init_repo(world);
    world.write_file(JAVA_FILE, NAMED_BEFORE);
    commit_all(world, "add the shop");
    git(world, &["checkout", "-q", "-b", "feature"]);
    world.write_file(JAVA_FILE, NAMED_AFTER);
    commit_all(world, "reset the counter");
}

#[given(
    "settings that report only changed lines and a method rule that reports unchanged lines"
)]
fn report_unchanged_settings(world: &mut E2eWorld) {
    let settings = settings_text().replace(
        "  temperature: 0\n",
        "  temperature: 0\n  only_changed_lines: true\n",
    );
    world.write_file(SETTINGS, &settings);
    world.write_file(
        &format!("{RULE_PATH}/{RULE_ID}.yaml"),
        &rule_text().replace(
            "report_unchanged_lines: false",
            "report_unchanged_lines: true",
        ),
    );
}

#[given("a stub model server that reports a violation quoting the name line of that method")]
fn stub_name_line(world: &mut E2eWorld) {
    let answer = format!(
        "{{\"violation\": true, \"line\": 4, \"quote\": \"{NAME_LINE}\", \"reason\": \"{REASON}\"}}"
    );
    stub(world).answer_when("isValid()", &answer);
}

#[then("the report lists the finding at the name line of the method")]
fn finding_at_name_line(world: &mut E2eWorld) {
    let all = report(world);
    let lines: Vec<&str> = world.output().stdout.lines().collect();
    let at = lines
        .iter()
        .position(|line| *line == JAVA_FILE)
        .unwrap_or_else(|| panic!("no line {JAVA_FILE}:\n{all}"));
    let parts: Vec<&str> = lines
        .get(at + 1)
        .copied()
        .unwrap_or_default()
        .split_whitespace()
        .collect();
    assert_eq!(
        parts.get(..3),
        Some(&["4:5", "[error]", RULE_ID][..]),
        "the finding line:\n{all}"
    );
    assert_eq!(
        lines.get(at + 2).map(|l| l.trim()),
        Some(NAME_LINE),
        "the quote line:\n{all}"
    );
}

#[given("a git repository with no change against the base")]
fn no_change(world: &mut E2eWorld) {
    base_repo(world);
    write_settings(world);
}

#[given("a stub model server that reports a violation only for the breaking method")]
fn stub_planted(world: &mut E2eWorld) {
    let answer = violation_answer();
    stub(world).answer_when(&format!("{BREAKING}()"), &answer);
}

#[given(expr = "a stub model server that does not list the configured model {string}")]
fn stub_without_model(world: &mut E2eWorld, model: String) {
    stub(world).set_models(&LISTED_MODELS);
    world.set_env("SMARTSA_MODEL", &model);
}

/// Six models, one more than the hint lists.
const LISTED_MODELS: [&str; 6] = [
    "model-a", "model-b", "model-c", "model-d", "model-e", "model-f",
];

#[given("settings naming a server address where nothing listens")]
fn nobody_listens(world: &mut E2eWorld) {
    let port = TcpListener::bind("127.0.0.1:0")
        .expect("bind a free local port")
        .local_addr()
        .expect("the free port")
        .port();
    world.set_env("SMARTSA_LLM_URL", &format!("http://127.0.0.1:{port}/v1"));
}

#[given(expr = "the API key variable holds the test key {string}")]
fn api_key(world: &mut E2eWorld, key: String) {
    world.set_env("SMARTSA_LLM_API_KEY", &key);
}

#[given("a cache file that holds no valid cache")]
fn broken_cache(world: &mut E2eWorld) {
    world.write_file(CACHE_FILE, "this is not a database, only invented text\n");
}

#[given("smartsa ran once on that change")]
fn ran_once(world: &mut E2eWorld) {
    world.run(&[]);
    world.check.requests_before = started_stub(world).requests().len();
    world.check.findings_before = finding_lines(world);
    assert!(
        !world.check.findings_before.is_empty(),
        "the first run reported no finding:\n{}",
        report(world)
    );
}

// ---------------------------------------------------------------- When

#[when(regex = r"^smartsa runs (?:with no mode option|again on the same change)$")]
fn runs(world: &mut E2eWorld) {
    world.run(&[]);
}

// ---------------------------------------------------------------- Then

#[then("the report lists one finding for the breaking method with its rule, quote and reason")]
fn planted_finding(world: &mut E2eWorld) {
    let stdout = &world.output().stdout;
    let all = report(world);
    let lines: Vec<&str> = stdout.lines().collect();
    let at = lines
        .iter()
        .position(|line| *line == JAVA_FILE)
        .unwrap_or_else(|| panic!("no line {JAVA_FILE}:\n{all}"));
    let parts: Vec<&str> = lines
        .get(at + 1)
        .copied()
        .unwrap_or_default()
        .split_whitespace()
        .collect();
    let expected: Vec<&str> = ["5:9", "[error]", RULE_ID]
        .into_iter()
        .chain(RULE_NAME.split_whitespace())
        .chain(["in", "Shop.isValid"])
        .collect();
    assert_eq!(parts, expected, "the finding line:\n{all}");
    assert_eq!(
        lines.get(at + 2).map(|l| l.trim()),
        Some(QUOTE),
        "the quote line:\n{all}"
    );
    assert_eq!(
        lines.get(at + 3).map(|l| l.trim()),
        Some(format!("→ {REASON}").as_str()),
        "the reason line:\n{all}"
    );
    assert_eq!(
        finding_lines(world).len(),
        3,
        "one finding of three lines:\n{all}"
    );
}

#[then("the report says no findings in 0 pieces")]
fn no_findings(world: &mut E2eWorld) {
    let all = report(world);
    assert!(
        world
            .output()
            .stdout
            .lines()
            .any(|line| line == "[ok] no findings in 0 pieces"),
        "no ok line:\n{all}"
    );
}

#[then(regex = r"^the model server received no (?:new )?request$")]
fn no_request(world: &mut E2eWorld) {
    let all = report(world);
    let requests = started_stub(world).requests();
    let before = world.check.requests_before;
    assert_eq!(
        requests.len(),
        before,
        "new requests: {:?}\n{all}",
        &requests[before.min(requests.len())..]
    );
}

#[then("the model server was asked about both pairs")]
fn asked_both(world: &mut E2eWorld) {
    let all = report(world);
    let chats = started_stub(world).chat_requests();
    for name in [BREAKING, "total"] {
        let needle = format!("{name}()");
        assert!(
            chats.iter().any(|r| r.body.contains(&needle)),
            "no chat request about {name} ({} requests)\n{all}",
            chats.len()
        );
    }
}

#[then(regex = r"^the report shows the same findings and (\d+) cache hits$")]
fn same_findings_cached(world: &mut E2eWorld, hits: u32) {
    let all = report(world);
    assert_eq!(
        finding_lines(world),
        world.check.findings_before,
        "the findings of the second run:\n{all}"
    );
    let cached = format!("{hits} cached");
    assert!(
        world.output().stdout.lines().any(|l| l.contains(&cached)),
        "the summary has no {cached:?}:\n{all}"
    );
}

#[then(regex = r"^the error stream names (the server address|the model .+) and gives a hint$")]
fn names_and_hints(world: &mut E2eWorld, what: String) {
    let all = report(world);
    let needle = if what == "the server address" {
        world_env_url(world)
    } else {
        what.trim_start_matches("the model ")
            .trim_matches('"')
            .to_owned()
    };
    let stderr = &world.output().stderr;
    let error = stderr
        .lines()
        .find(|line| line.starts_with("error: "))
        .unwrap_or_else(|| panic!("no error line:\n{all}"));
    assert!(
        error.contains(&needle),
        "the error line has no {needle}:\n{all}"
    );
    if what != "the server address" {
        let hint = format!(
            "hint: pick one of: {} (settings.model, --model)",
            LISTED_MODELS[..5].join(", ")
        );
        assert!(
            stderr.lines().any(|line| line == hint),
            "no line {hint:?}:\n{all}"
        );
    }
    assert!(
        stderr.lines().any(|line| line.starts_with("hint: ")),
        "no hint line:\n{all}"
    );
}

fn world_env_url(world: &E2eWorld) -> String {
    world
        .env_value("SMARTSA_LLM_URL")
        .expect("the scenario named a server address")
}

#[then("the error stream holds a warning about the cache")]
fn cache_warning(world: &mut E2eWorld) {
    let all = report(world);
    assert!(
        world
            .output()
            .stderr
            .lines()
            .any(|l| l.starts_with("warning: the result cache")),
        "no cache warning:\n{all}"
    );
}

#[then(expr = "the model server received the test key {string} as the bearer token")]
fn bearer_seen(world: &mut E2eWorld, key: String) {
    let all = report(world);
    let chats = started_stub(world).chat_requests();
    let bearer = format!("Bearer {key}");
    assert!(!chats.is_empty(), "no chat request\n{all}");
    assert!(
        chats
            .iter()
            .all(|r| r.authorization.as_deref() == Some(bearer.as_str())),
        "authorization headers: {:?}\n{all}",
        chats
            .iter()
            .map(|r| r.authorization.clone())
            .collect::<Vec<_>>()
    );
}

#[then(expr = "neither the report nor the error stream shows {string}")]
fn key_hidden(world: &mut E2eWorld, key: String) {
    let all = report(world);
    let out = world.output();
    assert!(
        !out.stdout.contains(&key) && !out.stderr.contains(&key),
        "the key shows:\n{all}"
    );
}
