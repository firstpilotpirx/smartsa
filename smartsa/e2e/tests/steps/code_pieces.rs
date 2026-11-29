//! Steps of the code-pieces capability: a temp git repository with invented
//! code in five languages, a settings file with the scenario's rules, and
//! the dry run listing read back from the output.

use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write as _;
use std::fs;
use std::process::Command;

use cucumber::{given, then, when};

use super::world::E2eWorld;

const ESC: &str = "\x1b[";
const SETTINGS: &str = "smartsa.yaml";
const RULE_PATH: &str = ".smartsa/rules";
/// The rule a scenario makes available but leaves off.
const OFF_RULE: &str = "W01";
const DIFF_FILE: &str = "change.diff";
const GO_FILE: &str = "app/shop.go";
const JAVA_FILE: &str = "src/Shop.java";
const RUST_FILE: &str = "src/shop.rs";
const PYTHON_FILE: &str = "app/shop.py";
const TS_FILE: &str = "web/shop.ts";
/// A Go file the scenario writes but never adds to git.
const UNTRACKED_GO_FILE: &str = "app/fresh.go";
const FIVE_FILES: [&str; 5] = [JAVA_FILE, GO_FILE, RUST_FILE, PYTHON_FILE, TS_FILE];
const ALL_LANGUAGES: [&str; 5] = ["java", "go", "rust", "python", "typescript"];

/// One rule file of the scenario's rule path.
#[derive(Debug, Clone)]
pub struct RuleDef {
    id: String,
    name: String,
    scope: String,
    languages: Vec<String>,
    votes: u32,
    name_regex: Option<String>,
    skip_regex: Option<String>,
    /// The size limit, first and last line count, if any.
    lines: Option<(u32, u32)>,
    /// Whether the settings turn the rule on.
    on: bool,
}

impl RuleDef {
    fn new(id: &str, name: &str, scope: &str, languages: &[&str]) -> Self {
        Self {
            id: id.to_owned(),
            name: name.to_owned(),
            scope: scope.to_owned(),
            languages: languages.iter().map(|l| (*l).to_owned()).collect(),
            votes: 1,
            name_regex: None,
            skip_regex: None,
            lines: None,
            on: true,
        }
    }

    /// The text of the rule's own file.
    fn yaml(&self) -> String {
        let quoted = |value: &Option<String>| {
            value
                .as_ref()
                .map_or_else(|| "null".to_owned(), |text| format!("'{text}'"))
        };
        format!(
            "# An invented rule of the tests.\nid: {id}\nname: {name}\nseverity: error\nscope: {scope}\nlines: {lines}\nvotes: {votes}\nquote_required: false\ncallee_signatures: false\nneeds_message: false\nreport_unchanged_lines: false\npair: null\nprompt:\n  question: Is this code wrong?\n  violation_if:\n    - it is wrong\n  not_violation:\n    - it is right\nlanguage_sets:\n  - languages: [{languages}]\n    paths: null\n    name_regex: {name_regex}\n    body_regex: null\n    skip_if_regex: {skip}\n    pair_paths: null\n    examples: []\n",
            id = self.id,
            name = self.name,
            scope = self.scope,
            votes = self.votes,
            languages = self.languages.join(", "),
            name_regex = quoted(&self.name_regex),
            skip = quoted(&self.skip_regex),
            lines = self.lines.map_or_else(
                || "null".to_owned(),
                |(min, max)| format!("{{min: {min}, max: {max}}}")
            ),
        )
    }
}

/// What a code-pieces scenario builds and expects.
#[derive(Debug, Default)]
pub struct CodeState {
    rules: Vec<RuleDef>,
    exclude_paths: Vec<String>,
    /// Commit ids, in the order the scenario made them.
    commits: Vec<String>,
    /// A unified diff the scenario made.
    diff: String,
    /// The methods a Then step names, by the words the step uses.
    roles: BTreeMap<String, Vec<String>>,
    /// A prompt template that replaces the default one.
    template: Option<String>,
    /// Rule files taken whole from a fixture, turned on: id and file text.
    pub fixture_rules: Vec<(String, String)>,
    /// Text a Then step expects in a prompt, by the words the step uses.
    expected: BTreeMap<String, String>,
}

/// One pair line of the listing, under its file path.
#[derive(Debug, Clone, PartialEq, Eq)]
struct Pair {
    path: String,
    range: String,
    scope: String,
    name: String,
    id: String,
}

// ---------------------------------------------------------------- code text

/// The text of a file of `path`'s language with one method per name. Each
/// method is four lines; its second line holds `mark-<name>`.
fn source(path: &str, names: &[&str], annotation: Option<&str>) -> String {
    let methods: Vec<String> = names
        .iter()
        .map(|name| method(path, name, annotation))
        .collect();
    let body = methods.join("\n");
    match extension(path) {
        "java" => format!("public class Shop {{\n{body}}}\n"),
        "go" => format!("package app\n\n{body}"),
        _ => body,
    }
}

fn method(path: &str, name: &str, annotation: Option<&str>) -> String {
    match extension(path) {
        "java" => {
            let above = annotation.map_or_else(String::new, |a| format!("    @{a}\n"));
            format!(
                "{above}    public int {name}() {{\n        int value = 1; // mark-{name}\n        return value;\n    }}\n"
            )
        }
        "go" => format!("func {name}() int {{\n\tvalue := 1 // mark-{name}\n\treturn value\n}}\n"),
        "rs" => {
            format!("pub fn {name}() -> i32 {{\n    let value = 1; // mark-{name}\n    value\n}}\n")
        }
        "py" => format!(
            "def {name}():\n    value = 1  # mark-{name}\n    value += 0\n    return value\n"
        ),
        "ts" => format!(
            "export function {name}(): number {{\n  const value = 1; // mark-{name}\n  return value;\n}}\n"
        ),
        "kt" => format!(
            "fun {name}(): Int {{\n    val value = 1 // mark-{name}\n    return value\n}}\n"
        ),
        other => panic!("no template for the extension {other}"),
    }
}

fn extension(path: &str) -> &str {
    path.rsplit_once('.').map_or("", |(_, ext)| ext)
}

/// The first and last line of method `name` in `text`.
fn method_range(text: &str, name: &str) -> String {
    let header = format!("{name}(");
    let start = text
        .lines()
        .position(|line| line.contains(&header))
        .unwrap_or_else(|| panic!("no method {name} in:\n{text}"))
        + 1;
    format!("{start}-{}", start + 3)
}

/// The line number of the mark line of `name` in `text`.
fn mark_line(text: &str, name: &str) -> usize {
    let mark = format!("mark-{name}");
    text.lines()
        .position(|line| line.ends_with(&mark))
        .unwrap_or_else(|| panic!("no mark of {name} in:\n{text}"))
        + 1
}

/// `line` with its first number raised by one.
fn bumped(line: &str) -> String {
    let start = line
        .find(|c: char| c.is_ascii_digit())
        .expect("a number on the mark line");
    let end = line[start..]
        .find(|c: char| !c.is_ascii_digit())
        .map_or(line.len(), |i| start + i);
    let number: u32 = line[start..end].parse().expect("a number");
    format!("{}{}{}", &line[..start], number + 1, &line[end..])
}

// ---------------------------------------------------------------- the folder

fn read(world: &E2eWorld, path: &str) -> String {
    fs::read_to_string(world.path().join(path)).expect("read a file of the scenario")
}

/// Writes a file of one method per name.
fn write_source(world: &E2eWorld, path: &str, names: &[&str]) {
    world.write_file(path, &source(path, names, None));
}

/// Changes one line inside method `name` of `path`.
fn change_method(world: &E2eWorld, path: &str, name: &str) {
    let text = read(world, path);
    let line = mark_line(&text, name);
    let changed: Vec<String> = text
        .lines()
        .enumerate()
        .map(|(i, l)| {
            if i + 1 == line {
                bumped(l)
            } else {
                l.to_owned()
            }
        })
        .collect();
    world.write_file(path, &format!("{}\n", changed.join("\n")));
}

/// Removes the line below the mark line of method `name` of `path`.
fn remove_line_in(world: &E2eWorld, path: &str, name: &str) {
    let text = read(world, path);
    let line = mark_line(&text, name);
    let kept: Vec<&str> = text
        .lines()
        .enumerate()
        .filter(|(i, _)| *i != line)
        .map(|(_, l)| l)
        .collect();
    world.write_file(path, &format!("{}\n", kept.join("\n")));
}

pub fn git(world: &E2eWorld, args: &[&str]) -> String {
    let output = Command::new("git")
        .arg("-C")
        .arg(world.path())
        .args(args)
        .output()
        .expect("git runs");
    assert!(
        output.status.success(),
        "git {args:?} failed:\n{}",
        String::from_utf8_lossy(&output.stderr)
    );
    String::from_utf8_lossy(&output.stdout).into_owned()
}

pub fn init_repo(world: &E2eWorld) {
    git(world, &["init", "-q", "-b", "main"]);
    git(world, &["config", "user.name", "Test Author"]);
    git(world, &["config", "user.email", "author@example.invalid"]);
    git(world, &["config", "commit.gpgsign", "false"]);
    // The settings file and the rule files are written untracked at the dry
    // run; they are YAML, a config language, so git must ignore them or the
    // uncommitted mode would cut them too.
    world.write_file(
        ".git/info/exclude",
        &format!("/{SETTINGS}\n/{RULE_PATH}/\n"),
    );
}

/// Commits every change of the folder and records the commit id.
fn commit(world: &mut E2eWorld, message: &str) {
    git(world, &["add", "-A"]);
    git(world, &["commit", "-q", "-m", message]);
    let id = git(world, &["rev-parse", "HEAD"]).trim().to_owned();
    world.code.commits.push(id);
}

fn role(world: &mut E2eWorld, words: &str, names: &[&str]) {
    world.code.roles.insert(
        words.to_owned(),
        names.iter().map(|n| (*n).to_owned()).collect(),
    );
}

/// A repository with one committed Go file of the methods `first` and `second`.
fn go_repo(world: &mut E2eWorld) {
    init_repo(world);
    write_source(world, GO_FILE, &["first", "second"]);
    commit(world, "add the shop");
}

fn settings_text(code: &CodeState) -> String {
    let exclude = code
        .exclude_paths
        .iter()
        .map(|glob| format!("\"{glob}\""))
        .collect::<Vec<_>>()
        .join(", ");
    let on = code
        .rules
        .iter()
        .filter(|rule| rule.on)
        .map(|rule| rule.id.as_str())
        .chain(code.fixture_rules.iter().map(|(id, _)| id.as_str()))
        .collect::<Vec<_>>()
        .join(", ");
    let mut text = format!(
        "# Invented test settings: fake model name, no secrets.\nsettings:\n  model: fake-model:1b\n  temperature: 0\n  exclude_paths: [{exclude}]\n  lines: {{min: 1, max: 500}}\n  parallel: 1\n  rule_paths: [{RULE_PATH}]\n  rules: [{on}]\n"
    );
    if let Some(template) = &code.template {
        text.push_str("\nprompt_template: |\n");
        text.push_str(template);
    }
    text
}

/// Writes the settings file and one rule file per rule of the scenario.
pub fn write_settings_and_rules(world: &E2eWorld) {
    world.write_file(SETTINGS, &settings_text(&world.code));
    for rule in &world.code.rules {
        world.write_file(&format!("{RULE_PATH}/{}.yaml", rule.id), &rule.yaml());
    }
    for (id, text) in &world.code.fixture_rules {
        world.write_file(&format!("{RULE_PATH}/{id}.yaml"), text);
    }
}

/// Writes the settings file and one rule file per rule (a method rule for
/// all five languages when the scenario named no rule) and runs a dry run
/// with `args`.
fn dry_run(world: &mut E2eWorld, args: &[String]) {
    if world.code.rules.is_empty() && world.code.fixture_rules.is_empty() {
        world
            .code
            .rules
            .push(RuleDef::new("M01", "Method rule", "method", &ALL_LANGUAGES));
    }
    write_settings_and_rules(world);
    let mut all = vec!["--dry-run".to_owned()];
    all.extend_from_slice(args);
    world.run(&all);
}

// ---------------------------------------------------------------- Given

#[given(
    "a git repository whose branch left the base branch main and then changed one method in a new commit"
)]
fn branch_left_main(world: &mut E2eWorld) {
    go_repo(world);
    git(world, &["checkout", "-q", "-b", "feature"]);
    change_method(world, GO_FILE, "first");
    commit(world, "change first");
    role(world, "the method changed in the commit", &["first"]);
}

#[given("an uncommitted change to another method")]
fn uncommitted_other(world: &mut E2eWorld) {
    change_method(world, GO_FILE, "second");
    role(
        world,
        "the method changed only in the working tree",
        &["second"],
    );
}

#[given("a git repository with three commits, each changing a different method")]
fn three_commits(world: &mut E2eWorld) {
    init_repo(world);
    write_source(world, GO_FILE, &["alpha", "beta", "gamma"]);
    commit(world, "add the shop");
    world.code.commits.clear();
    for name in ["alpha", "beta", "gamma"] {
        change_method(world, GO_FILE, name);
        commit(world, &format!("change {name}"));
    }
    role(
        world,
        "the methods changed by the second and third commits",
        &["beta", "gamma"],
    );
    role(world, "the method changed by the first commit", &["alpha"]);
}

#[given(
    "a git repository with one staged change and one unstaged change, each to a different method"
)]
fn staged_and_unstaged(world: &mut E2eWorld) {
    go_repo(world);
    change_method(world, GO_FILE, "first");
    git(world, &["add", GO_FILE]);
    change_method(world, GO_FILE, "second");
    role(world, "both methods", &["first", "second"]);
    role(world, "the method with the staged change", &["first"]);
    role(world, "the method with the unstaged change", &["second"]);
}

#[given("a git repository whose last two commits each change a different method")]
fn last_two_commits(world: &mut E2eWorld) {
    go_repo(world);
    change_method(world, GO_FILE, "first");
    commit(world, "change first");
    change_method(world, GO_FILE, "second");
    commit(world, "change second");
    role(world, "the method changed by the last commit", &["second"]);
}

#[given(
    regex = r"^a git repository and a unified diff (file )?that changes one method of a file in the working tree$"
)]
fn repo_and_diff(world: &mut E2eWorld, file: String) {
    go_repo(world);
    change_method(world, GO_FILE, "first");
    world.code.diff = git(world, &["diff"]);
    if !file.is_empty() {
        let diff = world.code.diff.clone();
        world.write_file(DIFF_FILE, &diff);
    }
    role(world, "that method", &["first"]);
}

#[given("a git repository with no changes and two tracked files of one method each")]
fn two_tracked_files(world: &mut E2eWorld) {
    init_repo(world);
    write_source(world, "app/a.go", &["alpha"]);
    write_source(world, "app/b.py", &["beta"]);
    commit(world, "add two files");
    role(world, "both methods", &["alpha", "beta"]);
}

#[given("a git repository with one tracked file of one method")]
fn one_tracked_file(world: &mut E2eWorld) {
    init_repo(world);
    write_source(world, "app/a.go", &["alpha"]);
    commit(world, "add one file");
}

#[given("an untracked file of one method that git does not ignore")]
fn untracked_method(world: &mut E2eWorld) {
    write_source(world, UNTRACKED_GO_FILE, &["beta"]);
    role(world, "both methods", &["alpha", "beta"]);
}

#[given("a git repository with one unstaged change to a method of a tracked file")]
fn one_unstaged_change(world: &mut E2eWorld) {
    go_repo(world);
    change_method(world, GO_FILE, "first");
}

#[given("an untracked Go file of one function")]
fn untracked_go_function(world: &mut E2eWorld) {
    write_source(world, UNTRACKED_GO_FILE, &["fresh"]);
    role(
        world,
        "the changed method and the function of the untracked file",
        &["first", "fresh"],
    );
}

#[given("a git repository with an untracked Python file of two functions")]
fn untracked_python(world: &mut E2eWorld) {
    go_repo(world);
    write_source(world, PYTHON_FILE, &["first", "second"]);
}

#[given("a git repository whose last commit only removed one line from inside a method")]
fn removed_line(world: &mut E2eWorld) {
    init_repo(world);
    write_source(world, PYTHON_FILE, &["first", "second"]);
    commit(world, "add the shop");
    remove_line_in(world, PYTHON_FILE, "first");
    commit(world, "remove a line");
    role(world, "that method", &["first"]);
}

#[given("a git repository whose settings exclude the folder generated")]
fn excludes_generated(world: &mut E2eWorld) {
    init_repo(world);
    world.code.exclude_paths.push("**/generated/**".to_owned());
}

#[given("a commit that changes a method in a file under generated and a method in another file")]
fn generated_and_other(world: &mut E2eWorld) {
    write_source(world, "generated/gen.go", &["alpha"]);
    write_source(world, GO_FILE, &["first"]);
    commit(world, "add the files");
    change_method(world, "generated/gen.go", "alpha");
    change_method(world, GO_FILE, "first");
    commit(world, "change both");
    role(world, "the method in the other file", &["first"]);
}

#[given("a git repository whose last commit changes a Kotlin file and a Go file")]
fn kotlin_and_go(world: &mut E2eWorld) {
    init_repo(world);
    write_source(world, "app/Shop.kt", &["first"]);
    write_source(world, GO_FILE, &["first"]);
    commit(world, "add the files");
    change_method(world, "app/Shop.kt", "first");
    change_method(world, GO_FILE, "first");
    commit(world, "change both");
}

#[given("a git repository whose last commit deletes a Java file")]
fn deletes_java(world: &mut E2eWorld) {
    init_repo(world);
    write_source(world, JAVA_FILE, &["first"]);
    write_source(world, GO_FILE, &["first"]);
    commit(world, "add the files");
    fs::remove_file(world.path().join(JAVA_FILE)).expect("delete the Java file");
    commit(world, "delete the Java file");
}

#[given(
    "a git repository with one Java, Go, Rust, Python and TypeScript file, each with two methods"
)]
fn five_files(world: &mut E2eWorld) {
    init_repo(world);
    for path in FIVE_FILES {
        write_source(world, path, &["first", "second"]);
    }
    commit(world, "add five files");
    role(world, "second method", &["second"]);
}

#[given("a commit that changes one line inside the first method of each file")]
fn change_first_of_each(world: &mut E2eWorld) {
    for path in FIVE_FILES {
        change_method(world, path, "first");
    }
    commit(world, "change every first method");
}

#[given("a git repository whose last commit changes one line inside a method of a Java class")]
fn java_class_change(world: &mut E2eWorld) {
    init_repo(world);
    write_source(world, JAVA_FILE, &["first", "second"]);
    commit(world, "add the class");
    change_method(world, JAVA_FILE, "first");
    commit(world, "change first");
}

#[given("a method rule for Java whose skip regex matches the annotation Cacheable")]
fn skip_cacheable(world: &mut E2eWorld) {
    let mut rule = RuleDef::new("K01", "Skip cached", "method", &["java"]);
    rule.skip_regex = Some("@Cacheable".to_owned());
    world.code.rules.push(rule);
}

#[given("a git repository whose last commit changes a Java method with that annotation above it")]
fn java_cacheable_change(world: &mut E2eWorld) {
    init_repo(world);
    world.write_file(JAVA_FILE, &source(JAVA_FILE, &["first"], Some("Cacheable")));
    commit(world, "add the class");
    change_method(world, JAVA_FILE, "first");
    commit(world, "change first");
    role(world, "that method", &["first"]);
}

#[given("a git repository with one tracked Rust file of two functions")]
fn rust_file(world: &mut E2eWorld) {
    init_repo(world);
    write_source(world, RUST_FILE, &["first", "second"]);
    commit(world, "add the file");
}

#[given("a git repository whose last commit changes the Go methods GetUser and SaveUser")]
fn get_and_save(world: &mut E2eWorld) {
    init_repo(world);
    write_source(world, GO_FILE, &["GetUser", "SaveUser"]);
    commit(world, "add the file");
    change_method(world, GO_FILE, "GetUser");
    change_method(world, GO_FILE, "SaveUser");
    commit(world, "change both");
}

#[given("a method rule for Go whose name regex matches names that start with Get")]
fn name_regex_get(world: &mut E2eWorld) {
    let mut rule = RuleDef::new("G01", "Getter rule", "method", &["go"]);
    rule.name_regex = Some("^Get".to_owned());
    world.code.rules.push(rule);
}

#[given(
    "a git repository whose last commit changes a Go method that two turned-on method rules fit"
)]
fn go_method_two_rules(world: &mut E2eWorld) {
    go_last_commit(world);
    world
        .code
        .rules
        .push(RuleDef::new("R01", "First rule", "method", &["go"]));
    world
        .code
        .rules
        .push(RuleDef::new("R02", "Second rule", "method", &["go"]));
}

#[given(
    "a git repository whose last commit changes a Go method that the method rules P01, P02 and Q01 fit"
)]
fn go_method_three_rules(world: &mut E2eWorld) {
    go_last_commit(world);
    for (id, name) in [
        ("P01", "First rule"),
        ("P02", "Second rule"),
        ("Q01", "Third rule"),
    ] {
        world
            .code
            .rules
            .push(RuleDef::new(id, name, "method", &["go"]));
    }
}

#[given(expr = "settings that turn on only the rule {word}")]
fn settings_turn_on_only(world: &mut E2eWorld, id: String) {
    for rule in &mut world.code.rules {
        rule.on = rule.id == id;
    }
}

#[given("an available method rule for Go that the settings do not turn on")]
fn rule_not_turned_on(world: &mut E2eWorld) {
    let mut rule = RuleDef::new(OFF_RULE, "Rule left off", "method", &["go"]);
    rule.on = false;
    world.code.rules.push(rule);
}

#[given(regex = r"^a git repository whose last commit changes (?:one|a) Go method$")]
fn go_one_method(world: &mut E2eWorld) {
    go_last_commit(world);
}

fn go_last_commit(world: &mut E2eWorld) {
    go_repo(world);
    change_method(world, GO_FILE, "first");
    commit(world, "change first");
    role(world, "that method", &["first"]);
}

#[given("two method rules for Go that fit it, the second with 3 votes")]
fn two_rules_votes(world: &mut E2eWorld) {
    world
        .code
        .rules
        .push(RuleDef::new("P01", "First rule", "method", &["go"]));
    let mut second = RuleDef::new("P02", "Second rule", "method", &["go"]);
    second.votes = 3;
    world.code.rules.push(second);
}

#[given(regex = r"^a git repository with no (?:uncommitted changes|branch named develop)$")]
fn clean_repo(world: &mut E2eWorld) {
    go_repo(world);
}

#[given("a folder with a valid settings file that is not a git repository")]
fn not_a_repo(_world: &mut E2eWorld) {
    // The settings file is written when the dry run starts.
}

#[given("a unified diff file that changes one method of a file in that folder")]
fn hand_made_diff(world: &mut E2eWorld) {
    write_source(world, GO_FILE, &["first", "second"]);
    let old = read(world, GO_FILE);
    change_method(world, GO_FILE, "first");
    let new = read(world, GO_FILE);
    let line = mark_line(&new, "first");
    let old_line = old.lines().nth(line - 1).expect("the old line");
    let new_line = new.lines().nth(line - 1).expect("the new line");
    let mut diff = String::new();
    write!(
        diff,
        "--- a/{GO_FILE}\n+++ b/{GO_FILE}\n@@ -{line},1 +{line},1 @@\n-{old_line}\n+{new_line}\n"
    )
    .expect("write the diff");
    world.write_file(DIFF_FILE, &diff);
    role(world, "that method", &["first"]);
}

#[given(
    "a git repository whose settings turn on a rule B01 with a name regex that does not compile"
)]
fn bad_regex(world: &mut E2eWorld) {
    go_repo(world);
    git(world, &["checkout", "-q", "-b", "feature"]);
    change_method(world, GO_FILE, "first");
    commit(world, "change first");
    let mut rule = RuleDef::new("B01", "Broken rule", "method", &["go"]);
    rule.name_regex = Some("(".to_owned());
    world.code.rules.push(rule);
}

// ---------------------------------------------------------------- When

#[when(regex = r"^the user asks for a dry run(?: with no check mode)?$")]
fn dry_run_default(world: &mut E2eWorld) {
    dry_run(world, &[]);
}

#[when("the user asks for a dry run with that diff on standard input")]
fn dry_run_stdin(world: &mut E2eWorld) {
    let diff = world.code.diff.clone();
    world.set_stdin(&diff);
    dry_run(world, &["--diff-file".to_owned(), "-".to_owned()]);
}

#[when(
    regex = r"^the user asks for a dry run of (the uncommitted changes|the staged changes|the unstaged changes|the last commit|every file|that diff file|the range from the first commit to the third|the branch against develop)(?: with (.+))?$"
)]
fn dry_run_mode(world: &mut E2eWorld, mode: String, with: String) {
    let mut args = mode_args(world, &mode);
    args.extend(with_args(world, &with));
    dry_run(world, &args);
}

#[when("the user asks for a dry run of the last commit and turns the first rule off")]
fn dry_run_skip_first(world: &mut E2eWorld) {
    let first = world.code.rules.first().expect("a rule").id.clone();
    dry_run(
        world,
        &["--last-commit".to_owned(), "--skip-rule".to_owned(), first],
    );
}

fn mode_args(world: &E2eWorld, mode: &str) -> Vec<String> {
    let args: Vec<String> = match mode {
        "the uncommitted changes" => vec!["--uncommitted".into()],
        "the staged changes" => vec!["--staged".into()],
        "the unstaged changes" => vec!["--unstaged".into()],
        "the last commit" => vec!["--last-commit".into()],
        "every file" => vec!["--all".into()],
        "that diff file" => vec!["--diff-file".into(), DIFF_FILE.into()],
        "the branch against develop" => vec!["--base".into(), "develop".into()],
        "the range from the first commit to the third" => {
            let commits = &world.code.commits;
            assert!(commits.len() >= 3, "three commits were made");
            vec!["--range".into(), format!("{}..{}", commits[0], commits[2])]
        }
        other => panic!("no mode {other}"),
    };
    args
}

/// Rules and options the `with …` part of a dry run step names.
fn with_args(world: &mut E2eWorld, with: &str) -> Vec<String> {
    let rules = &mut world.code.rules;
    match with {
        "" | "the output sent to a file" => Vec::new(),
        "colour set to always and the output sent to a file" => {
            vec!["--color".into(), "always".into()]
        }
        "a method rule for all five languages" => {
            rules.push(RuleDef::new("M01", "Method rule", "method", &ALL_LANGUAGES));
            Vec::new()
        }
        "a class rule and a file rule for Java" => {
            rules.push(RuleDef::new("Y01", "Class rule", "class", &["java"]));
            rules.push(RuleDef::new("F01", "File rule", "file", &["java"]));
            Vec::new()
        }
        "a method rule and a diff rule for Rust" => {
            rules.push(RuleDef::new("M01", "Method rule", "method", &["rust"]));
            rules.push(RuleDef::new("Z01", "Diff rule", "diff", &["rust"]));
            Vec::new()
        }
        "a method rule and a diff rule for Python" => {
            rules.push(RuleDef::new("M01", "Method rule", "method", &["python"]));
            rules.push(RuleDef::new("Z01", "Diff rule", "diff", &["python"]));
            Vec::new()
        }
        "a class rule and a package rule for Java" => {
            rules.push(RuleDef::new("Y01", "Class rule", "class", &["java"]));
            rules.push(package_rule("java"));
            Vec::new()
        }
        other if other.starts_with("a package rule for ") => {
            let language = language_id(&other["a package rule for ".len()..]);
            rules.push(package_rule(language));
            Vec::new()
        }
        other if other.starts_with("a change rule for ") => {
            let language = language_id(&other["a change rule for ".len()..]);
            rules.push(change_rule(language));
            Vec::new()
        }
        "only the first rule" => {
            let first = rules.first().expect("a rule").id.clone();
            vec!["--rule".into(), first]
        }
        other => match other.strip_prefix("only the prefix ") {
            Some(prefix) => vec!["--rule".into(), prefix.to_owned()],
            None => panic!("no dry run part {other:?}"),
        },
    }
}

// ---------------------------------------------------------------- Then

/// The pair lines of the listing, each with the file path above it.
fn pairs(world: &E2eWorld) -> Vec<Pair> {
    let stdout = &world.output().stdout;
    assert!(
        stdout.starts_with("dry run: "),
        "no dry run listing:\n{stdout}\nstderr:\n{}",
        world.output().stderr
    );
    let mut path = String::new();
    let mut found = Vec::new();
    for line in stdout.lines().skip(1) {
        if line.is_empty() || line.contains(" · ") {
            continue;
        }
        if !line.starts_with(' ') {
            line.clone_into(&mut path);
            continue;
        }
        let parts: Vec<&str> = line.split_whitespace().collect();
        assert!(parts.len() >= 4, "a short pair line {line:?}");
        found.push(Pair {
            path: path.clone(),
            range: parts[0].to_owned(),
            scope: parts[1].to_owned(),
            name: parts[2].to_owned(),
            id: parts[3].to_owned(),
        });
    }
    found
}

fn listed_methods(world: &E2eWorld) -> BTreeSet<String> {
    pairs(world)
        .into_iter()
        .filter(|pair| pair.scope == "method")
        .map(|pair| pair.name)
        .collect()
}

fn role_names(world: &E2eWorld, words: &str) -> Vec<String> {
    world
        .code
        .roles
        .get(words)
        .cloned()
        .unwrap_or_else(|| panic!("the scenario named no {words:?}"))
}

#[then(regex = r"^the output lists (only .+|no .+|both .+|one .+|that method|the .+)$")]
fn output_lists(world: &mut E2eWorld, what: String) {
    let all = pairs(world);
    let stdout = world.output().stdout.clone();
    match what.as_str() {
        "only pieces of the Go file" => {
            assert!(!all.is_empty(), "no pair listed:\n{stdout}");
            assert!(
                all.iter().all(|pair| std::path::Path::new(&pair.path)
                    .extension()
                    .is_some_and(|ext| ext == "go")),
                "a piece of another file:\n{stdout}"
            );
        }
        "no piece of that file" => {
            assert!(stdout.contains(" pieces"), "no summary:\n{stdout}");
            assert!(
                all.iter().all(|pair| pair.path != JAVA_FILE),
                "the deleted file is listed:\n{stdout}"
            );
        }
        "the first method of each file from its first line to its last line" => {
            for path in FIVE_FILES {
                let range = method_range(&read(world, path), "first");
                let found = all.iter().any(|pair| {
                    pair.path == path
                        && pair.scope == "method"
                        && pair.name == "first"
                        && pair.range == range
                });
                assert!(found, "no method first {range} of {path}:\n{stdout}");
            }
        }
        "the class from its first line to its last line with the class rule" => {
            let lines = read(world, JAVA_FILE).lines().count();
            let expected = pair(JAVA_FILE, &format!("1-{lines}"), "class", "Shop", "Y01");
            assert!(all.contains(&expected), "no {expected:?}:\n{stdout}");
        }
        "the whole file with the file rule" => {
            let lines = read(world, JAVA_FILE).lines().count();
            let expected = pair(JAVA_FILE, &format!("1-{lines}"), "file", "Shop.java", "F01");
            assert!(all.contains(&expected), "no {expected:?}:\n{stdout}");
        }
        "no pair with that rule" => {
            assert!(stdout.contains(" piece"), "no summary:\n{stdout}");
            assert!(
                all.iter().all(|p| p.id != OFF_RULE),
                "a pair with the rule left off:\n{stdout}"
            );
        }
        "no pair of that method with the rule" => {
            assert!(!stdout.contains(" 0 pieces"), "nothing was cut:\n{stdout}");
            let names = role_names(world, "that method");
            assert!(
                !all.iter()
                    .any(|p| names.contains(&p.name) && p.scope == "method" && p.id == "K01"),
                "the method is paired with the rule:\n{stdout}"
            );
        }
        "both functions with the method rule" => {
            for name in ["first", "second"] {
                let found = all
                    .iter()
                    .any(|p| p.scope == "method" && p.name == name && p.id == "M01");
                assert!(found, "no function {name} with M01:\n{stdout}");
            }
        }
        "one diff piece from the first line of the file to its last line" => {
            let lines = read(world, PYTHON_FILE).lines().count();
            let diff: Vec<&Pair> = all.iter().filter(|p| p.id == "Z01").collect();
            assert_eq!(diff.len(), 1, "diff pairs:\n{stdout}");
            assert_eq!(
                (diff[0].path.as_str(), diff[0].range.as_str()),
                (PYTHON_FILE, format!("1-{lines}").as_str()),
                "the diff pair:\n{stdout}"
            );
        }
        "no pair with the diff rule" => {
            assert!(
                all.iter().all(|p| p.id != "Z01"),
                "a pair with the diff rule:\n{stdout}"
            );
        }
        "the file path, then one line per rule with the method's line range and name" => {
            assert_rule_lines(world, &stdout);
        }
        other => {
            if !assert_package_lists(world, &all, other, &stdout) {
                assert_role(world, other, &stdout);
            }
        }
    }
}

/// Checks the dry-run lines of the package, moved-class and change-rule steps; false when `what` names none of them.
fn assert_package_lists(world: &mut E2eWorld, all: &[Pair], what: &str, stdout: &str) -> bool {
    match what {
        "no pair with the change rule" => {
            assert_eq!(
                world.output().code,
                Some(0),
                "the dry run failed:\n{stdout}"
            );
            assert!(stdout.contains(" piece"), "no summary:\n{stdout}");
            assert!(
                all.iter().all(|p| p.id != CHANGE_RULE),
                "a pair with the change rule:\n{stdout}"
            );
        }
        "one package piece com.acme.billing under the folder's path with the package rule" => {
            assert_package_pieces(
                all,
                &[(&format!("{BILLING_FOLDER}/"), BILLING_PACKAGE)],
                stdout,
            );
        }
        "the package piece billing of that folder, listing only the file that is left" => {
            assert_package_pieces(
                all,
                &[(&format!("{GO_BILLING_FOLDER}/"), "billing")],
                stdout,
            );
            let prompt = package_prompt(world);
            assert!(
                prompt.contains("invoice.go"),
                "the left file is not listed:\n{prompt}"
            );
            assert!(
                !prompt.contains("payment.go"),
                "the deleted file is listed:\n{prompt}"
            );
        }
        "the package pieces acme.billing and acme.orders" => {
            assert_package_pieces(
                all,
                &[
                    (&format!("{PY_BILLING_FOLDER}/"), "acme.billing"),
                    (&format!("{PY_ORDERS_FOLDER}/"), "acme.orders"),
                ],
                stdout,
            );
        }
        "the class piece of its class with the class rule" => {
            let found = all.iter().any(|p| {
                p.path == format!("{ORDERS_FOLDER}/Invoice.java")
                    && p.scope == "class"
                    && p.name == "Invoice"
                    && p.id == "Y01"
            });
            assert!(found, "no class piece of the moved class:\n{stdout}");
        }
        "the package pieces of the old and the new folder with the package rule" => {
            assert_package_pieces(
                all,
                &[
                    (&format!("{BILLING_FOLDER}/"), BILLING_PACKAGE),
                    (&format!("{ORDERS_FOLDER}/"), ORDERS_PACKAGE),
                ],
                stdout,
            );
        }
        _ => return false,
    }
    true
}

fn pair(path: &str, range: &str, scope: &str, name: &str, id: &str) -> Pair {
    Pair {
        path: path.to_owned(),
        range: range.to_owned(),
        scope: scope.to_owned(),
        name: name.to_owned(),
        id: id.to_owned(),
    }
}

fn assert_rule_lines(world: &E2eWorld, stdout: &str) {
    let range = method_range(&read(world, GO_FILE), "first");
    let lines: Vec<&str> = stdout.lines().collect();
    let at = lines
        .iter()
        .position(|line| *line == GO_FILE)
        .unwrap_or_else(|| panic!("no line {GO_FILE}:\n{stdout}"));
    for (offset, id) in ["P01", "P02"].iter().enumerate() {
        let line = lines.get(at + 1 + offset).copied().unwrap_or_default();
        let parts: Vec<&str> = line.split_whitespace().collect();
        assert_eq!(
            parts.get(..4),
            Some(&[range.as_str(), "method", "first", id][..]),
            "pair line {offset} under the path:\n{stdout}"
        );
    }
}

/// `the output lists <role>`, `only <role>` or `no <role>`.
fn assert_role(world: &E2eWorld, words: &str, stdout: &str) {
    let listed = listed_methods(world);
    if let Some(rest) = words.strip_prefix("only ") {
        let expected: BTreeSet<String> = role_names(world, rest).into_iter().collect();
        assert_eq!(listed, expected, "methods listed:\n{stdout}");
    } else if let Some(rest) = words.strip_prefix("no ") {
        for name in role_names(world, rest) {
            assert!(
                !listed.contains(&name),
                "method {name} is listed:\n{stdout}"
            );
        }
    } else {
        for name in role_names(world, words) {
            assert!(
                listed.contains(&name),
                "method {name} is not listed:\n{stdout}"
            );
        }
    }
}

#[then(regex = r"^the output does not list (.+)$")]
fn output_does_not_list(world: &mut E2eWorld, words: String) {
    let listed = listed_methods(world);
    for name in role_names(world, &words) {
        assert!(
            !listed.contains(&name),
            "method {name} is listed:\n{}",
            world.output().stdout
        );
    }
}

#[then(regex = r"^the output pairs the (rule with GetUser|method with the first rule) only$")]
fn pairs_only(world: &mut E2eWorld, what: String) {
    let all = pairs(world);
    let stdout = &world.output().stdout;
    let (expected, got): (Vec<&str>, Vec<String>) = if what == "rule with GetUser" {
        let got = all.iter().filter(|p| p.id == "G01").map(|p| p.name.clone());
        (vec!["GetUser"], got.collect())
    } else {
        let got = all
            .iter()
            .filter(|p| p.scope == "method" && p.name == "first")
            .map(|p| p.id.clone());
        (vec!["R01"], got.collect())
    };
    assert_eq!(got, expected, "pairs:\n{stdout}");
}

#[then(regex = r"^the output pairs the method with ([A-Z]+[0-9]+) and ([A-Z]+[0-9]+) only$")]
fn pairs_two_only(world: &mut E2eWorld, first: String, second: String) {
    assert_first_method_rules(world, &[first, second]);
}

#[then(regex = r"^the output pairs the method with the second rule only$")]
fn pairs_second_only(world: &mut E2eWorld) {
    assert_first_method_rules(world, &["R02".to_owned()]);
}

/// Checks the method `first` is paired with `expected` rule ids only, in order.
fn assert_first_method_rules(world: &E2eWorld, expected: &[String]) {
    let ids: Vec<String> = pairs(world)
        .into_iter()
        .filter(|p| p.scope == "method" && p.name == "first")
        .map(|p| p.id)
        .collect();
    assert_eq!(ids, expected, "pairs:\n{}", world.output().stdout);
}

fn counted(number: u32, word: &str) -> String {
    if number == 1 {
        format!("{number} {word}")
    } else {
        format!("{number} {word}s")
    }
}

#[then(
    regex = r"^the summary line reads (\d+) pairs?, (\d+) model calls?, (\d+) pieces? and (\d+) files?$"
)]
fn summary_reads(world: &mut E2eWorld, pairs: u32, calls: u32, pieces: u32, files: u32) {
    let expected = [
        counted(pairs, "pair"),
        counted(calls, "model call"),
        counted(pieces, "piece"),
        counted(files, "file"),
    ]
    .join(" · ");
    let stdout = &world.output().stdout;
    let last = stdout.lines().last().unwrap_or_default();
    assert_eq!(last, expected, "summary line of:\n{stdout}");
}

#[then("the output holds no colour codes")]
fn stdout_plain(world: &mut E2eWorld) {
    let stdout = &world.output().stdout;
    assert!(stdout.starts_with("dry run: "), "no listing:\n{stdout}");
    assert!(
        !stdout.contains(ESC),
        "stdout has colour codes:\n{stdout:?}"
    );
}

#[then("the output holds colour codes")]
fn stdout_coloured(world: &mut E2eWorld) {
    let stdout = &world.output().stdout;
    assert!(
        stdout.contains(ESC),
        "stdout has no colour codes:\n{stdout:?}"
    );
}

#[then(
    regex = r"^the error output (says the folder is not a git repository|names develop|names the rule B01 and its name regex key) and has a hint line$"
)]
fn error_and_hint(world: &mut E2eWorld, what: String) {
    let stderr = &world.output().stderr;
    let needles: &[&str] = match what.as_str() {
        "says the folder is not a git repository" => &["not a git repository"],
        "names develop" => &["develop"],
        _ => &["B01", "name_regex"],
    };
    let error = stderr
        .lines()
        .find(|line| line.starts_with("error: "))
        .unwrap_or_else(|| panic!("no error line:\n{stderr}"));
    for needle in needles {
        assert!(
            error.contains(needle),
            "the error line has no {needle}:\n{stderr}"
        );
    }
    assert!(
        stderr.lines().any(|line| line.starts_with("hint: ")),
        "no hint line:\n{stderr}"
    );
}

// ---------------------------------------------------------------- piece facts

/// One method of a type and the facts the cutter must find for it.
struct FactCase {
    path: &'static str,
    text: &'static str,
    function: &'static str,
    package: &'static str,
    class: &'static str,
    signature: &'static str,
    place: &'static str,
}

/// Invented code: one method of a type per language; each mark line holds
/// `mark-<function>`.
const FACT_CASES: [FactCase; 5] = [
    FactCase {
        path: "src/main/java/com/acme/shop/Shop.java",
        text: "package com.acme.shop;\n\npublic class Shop {\n    private int count;\n\n    public int total() {\n        int value = 1; // mark-total\n        return value;\n    }\n}\n",
        function: "total",
        package: "com.acme.shop",
        class: "Shop",
        signature: "public int total()",
        place: "com.acme.shop.Shop.total",
    },
    FactCase {
        path: "app/shop.go",
        text: "package shop\n\ntype Shop struct{}\n\nfunc (s *Shop) Total() int {\n\tvalue := 1 // mark-Total\n\treturn value\n}\n",
        function: "Total",
        package: "shop",
        class: "Shop",
        signature: "func (s *Shop) Total() int",
        place: "shop.Shop.Total",
    },
    FactCase {
        path: "src/shop/order.rs",
        text: "pub struct Order;\n\nimpl Order {\n    pub fn total(&self) -> i32 {\n        let value = 1; // mark-total\n        value\n    }\n}\n",
        function: "total",
        package: "shop::order",
        class: "Order",
        signature: "pub fn total(&self) -> i32",
        place: "shop::order::Order::total",
    },
    FactCase {
        path: "src/acme/shop.py",
        text: "class Shop:\n    def total(self) -> int:\n        value = 1  # mark-total\n        return value\n",
        function: "total",
        package: "acme.shop",
        class: "Shop",
        signature: "def total(self) -> int",
        place: "acme.shop.Shop.total",
    },
    FactCase {
        path: "web/shop.ts",
        text: "export class Shop {\n  total(): number {\n    const value = 1; // mark-total\n    return value;\n  }\n}\n",
        function: "total",
        package: "web/shop",
        class: "Shop",
        signature: "total(): number",
        place: "Shop.total",
    },
];

/// A template naming each piece fact on its own line.
const FACT_TEMPLATE: &str = "  RULE: {name}\n  File: {path}\n  Package: {package}\n  Class: {class}\n  Function: {function}\n  Signature: {signature}\n  CODE ({language}):\n  {code}\n  Answer with JSON only: {\"violation\": true|false, \"line\": 1}\n";

#[given(
    "a git repository with one Java, Go, Rust, Python and TypeScript file, each holding a method of a type"
)]
fn five_typed_methods(world: &mut E2eWorld) {
    init_repo(world);
    for case in &FACT_CASES {
        world.write_file(case.path, case.text);
    }
    commit(world, "add five typed methods");
}

#[given("a commit that changes one line inside that method in each file")]
fn change_each_typed_method(world: &mut E2eWorld) {
    for case in &FACT_CASES {
        change_method(world, case.path, case.function);
    }
    commit(world, "change every method");
}

#[given("a stub model server that reports a violation in each method")]
fn stub_violation_each(world: &mut E2eWorld) {
    let answers: Vec<(String, String)> = FACT_CASES
        .iter()
        .map(|case| {
            let line = mark_line(&read(world, case.path), case.function);
            (
                format!("File: {}", case.path),
                format!(
                    "{{\"violation\": true, \"line\": {line}, \"quote\": \"\", \"reason\": \"the {} method breaks the rule\"}}",
                    case.function
                ),
            )
        })
        .collect();
    let stub = super::rule_check::stub(world);
    for (needle, answer) in &answers {
        stub.answer_when(needle, answer);
    }
}

#[when("the user checks the last commit with a method rule for all five languages")]
fn check_facts(world: &mut E2eWorld) {
    world
        .code
        .rules
        .push(RuleDef::new("M01", "Method rule", "method", &ALL_LANGUAGES));
    world.code.template = Some(FACT_TEMPLATE.to_owned());
    world.write_file(SETTINGS, &settings_text(&world.code));
    for rule in &world.code.rules {
        world.write_file(&format!("{RULE_PATH}/{}.yaml", rule.id), &rule.yaml());
    }
    world.set_env("SMARTSA_MODEL", super::stub_llm::STUB_MODELS[0]);
    world.run(&["--last-commit".to_owned()]);
}

fn run_text(world: &E2eWorld) -> String {
    let out = world.output();
    format!("stdout:\n{}\nstderr:\n{}", out.stdout, out.stderr)
}

#[then(
    "for each method the model receives its path, its package, its type as the class, its name as the function and its signature"
)]
fn prompts_hold_facts(world: &mut E2eWorld) {
    let all = run_text(world);
    let chats = world
        .llm
        .as_ref()
        .expect("the scenario started a stub model server")
        .chat_requests();
    for case in &FACT_CASES {
        let prompt = chats
            .iter()
            .map(|r| r.body.as_str())
            .find(|body| body.contains(&format!("File: {}", case.path)))
            .unwrap_or_else(|| panic!("no prompt names {}:\n{all}", case.path));
        for fact in [
            format!("Package: {}", case.package),
            format!("Class: {}", case.class),
            format!("Function: {}", case.function),
            format!("Signature: {}", case.signature),
        ] {
            assert!(
                prompt.contains(&fact),
                "the prompt for {} has no {fact:?}:\n{prompt}",
                case.path
            );
        }
    }
}

#[then("the report shows each finding with the place of its method")]
fn report_shows_places(world: &mut E2eWorld) {
    let all = run_text(world);
    let lines: Vec<&str> = world.output().stdout.lines().collect();
    for case in &FACT_CASES {
        let at = lines
            .iter()
            .position(|line| *line == case.path)
            .unwrap_or_else(|| panic!("no line {}:\n{all}", case.path));
        let head = lines.get(at + 1).copied().unwrap_or_default();
        let place = format!("  in {}", case.place);
        assert!(
            head.ends_with(&place),
            "the finding of {} does not end with {place:?}:\n{all}",
            case.path
        );
    }
}

// ---------------------------------------------------------------- change pieces

/// The change rule of the scenarios; no built-in rule has this id.
const CHANGE_RULE: &str = "V01";
const CHANGE_RULE_NAME: &str = "Change rule";
/// The labels of the built-in change prompt template.
const MESSAGE_LABEL: &str = "COMMIT MESSAGE:";
const BEFORE_LABEL: &str = "CODE BEFORE THE CHANGE";
const AFTER_LABEL: &str = "CODE AFTER THE CHANGE";
/// Invented commit messages of the branch scenario.
const SHOP_MESSAGE_ONE: &str = "Shop message one";
const SHOP_MESSAGE_TWO: &str = "Shop message two";
const OTHER_MESSAGE: &str = "Other file message";

fn change_rule(language: &str) -> RuleDef {
    RuleDef::new(CHANGE_RULE, CHANGE_RULE_NAME, "change", &[language])
}

/// The settings language id of a language name a step uses.
fn language_id(name: &str) -> &'static str {
    match name {
        "Go" => "go",
        "Java" => "java",
        "Python" => "python",
        "Rust" => "rust",
        "TypeScript" => "typescript",
        other => panic!("no language {other}"),
    }
}

/// The mark line of method `name` in the file `path` as it is now, trimmed.
fn mark_text(world: &E2eWorld, path: &str, name: &str) -> String {
    let text = read(world, path);
    let line = mark_line(&text, name);
    text.lines()
        .nth(line - 1)
        .expect("the mark line")
        .trim()
        .to_owned()
}

fn expect(world: &mut E2eWorld, words: &str, text: String) {
    world.code.expected.insert(words.to_owned(), text);
}

fn expected(world: &E2eWorld, words: &str) -> String {
    world
        .code
        .expected
        .get(words)
        .cloned()
        .unwrap_or_else(|| panic!("the scenario expects no {words:?}"))
}

#[given("a git repository whose last commit adds a new Python file of one function")]
fn new_python_file(world: &mut E2eWorld) {
    go_repo(world);
    write_source(world, PYTHON_FILE, &["fresh"]);
    commit(world, "add a new file");
}

#[given("a git repository whose last commit changes the return value of a Go method")]
fn go_return_changed(world: &mut E2eWorld) {
    go_repo(world);
    let before = mark_text(world, GO_FILE, "first");
    change_method(world, GO_FILE, "first");
    commit(world, "change first");
    let after = mark_text(world, GO_FILE, "first");
    expect(world, "before", before);
    expect(world, "after", after);
}

#[given("a git repository with a staged change and then an unstaged change to one Java method")]
fn java_staged_then_unstaged(world: &mut E2eWorld) {
    init_repo(world);
    write_source(world, JAVA_FILE, &["first", "second"]);
    commit(world, "add the class");
    change_method(world, JAVA_FILE, "first");
    git(world, &["add", JAVA_FILE]);
    let staged = mark_text(world, JAVA_FILE, "first");
    change_method(world, JAVA_FILE, "first");
    let after = mark_text(world, JAVA_FILE, "first");
    expect(world, "before", staged);
    expect(world, "after", after);
}

#[given(
    "a git repository whose branch left main and then made two commits that change one Go method and one commit that changes another file"
)]
fn branch_with_messages(world: &mut E2eWorld) {
    go_repo(world);
    git(world, &["checkout", "-q", "-b", "feature"]);
    change_method(world, GO_FILE, "first");
    commit(world, SHOP_MESSAGE_ONE);
    write_source(world, PYTHON_FILE, &["other"]);
    commit(world, OTHER_MESSAGE);
    change_method(world, GO_FILE, "first");
    commit(world, SHOP_MESSAGE_TWO);
}

#[given("a git repository with an uncommitted change to a Go method")]
fn go_uncommitted(world: &mut E2eWorld) {
    go_repo(world);
    change_method(world, GO_FILE, "first");
}

#[given(
    regex = r"^a change rule for (\w+)(?: that does not need a message)? and a stub model server$"
)]
fn change_rule_and_stub(world: &mut E2eWorld, language: String) {
    world.code.rules.push(change_rule(language_id(&language)));
    super::rule_check::stub(world);
}

#[when(
    regex = r"^smartsa checks (the last commit|the unstaged changes|the uncommitted changes|the branch against main)$"
)]
fn checks_mode(world: &mut E2eWorld, mode: String) {
    let mut args: Vec<String> = match mode.as_str() {
        "the last commit" => vec!["--last-commit".into()],
        "the unstaged changes" => vec!["--unstaged".into()],
        "the uncommitted changes" => vec!["--uncommitted".into()],
        "the branch against main" => vec!["--base".into(), "main".into()],
        other => panic!("no mode {other}"),
    };
    args.push("--no-cache".into());
    if !world.code.rules.is_empty() || !world.code.fixture_rules.is_empty() {
        write_settings_and_rules(world);
    }
    world.set_env("SMARTSA_MODEL", super::stub_llm::STUB_MODELS[0]);
    world.run(&args);
}

/// The prompt text of every chat request, the messages' contents joined.
fn prompts(world: &E2eWorld) -> Vec<String> {
    world
        .llm
        .as_ref()
        .expect("the scenario started a stub model server")
        .chat_requests()
        .iter()
        .map(|request| {
            let body: serde_json::Value =
                serde_json::from_str(&request.body).expect("a JSON chat request");
            body["messages"]
                .as_array()
                .expect("the chat messages")
                .iter()
                .filter_map(|message| message["content"].as_str())
                .collect::<Vec<_>>()
                .join("\n")
        })
        .collect()
}

/// The parts of the change prompt: (message, before, after).
fn change_parts(world: &E2eWorld) -> (String, String, String) {
    let all = run_text(world);
    let rule = format!("RULE: {CHANGE_RULE_NAME}");
    let prompt = prompts(world)
        .into_iter()
        .find(|prompt| prompt.contains(&rule))
        .unwrap_or_else(|| panic!("the model was not asked with the change rule:\n{all}"));
    let part = |from: &str, to: &str| {
        let start = prompt
            .find(from)
            .unwrap_or_else(|| panic!("no {from:?} in the prompt:\n{prompt}"))
            + from.len();
        let end = prompt[start..]
            .find(to)
            .map_or(prompt.len(), |at| start + at);
        prompt[start..end].to_owned()
    };
    (
        part(MESSAGE_LABEL, BEFORE_LABEL),
        part(BEFORE_LABEL, AFTER_LABEL),
        part(AFTER_LABEL, "Answer"),
    )
}

#[then(
    regex = r"^the model is asked with the (method's code before the commit and its code after it|staged code of the method as the code before the change)$"
)]
fn asked_before_and_after(world: &mut E2eWorld) {
    let (_, before, after) = change_parts(world);
    let (old, new) = (expected(world, "before"), expected(world, "after"));
    assert!(
        before.contains(&old),
        "the code before has no {old:?}:\n{before}"
    );
    assert!(
        !before.contains(&new),
        "the code before has {new:?}:\n{before}"
    );
    assert!(
        after.contains(&new),
        "the code after has no {new:?}:\n{after}"
    );
}

#[then(
    "the model is asked with the messages of the two commits that change the method's file, oldest first"
)]
fn asked_with_messages(world: &mut E2eWorld) {
    let (message, _, _) = change_parts(world);
    let one = message.find(SHOP_MESSAGE_ONE);
    let two = message.find(SHOP_MESSAGE_TWO);
    assert!(
        matches!((one, two), (Some(a), Some(b)) if a < b),
        "the messages are not both there, oldest first:\n{message}"
    );
}

#[then("the model is not asked with the message of the other commit")]
fn not_asked_with_other(world: &mut E2eWorld) {
    let (message, _, _) = change_parts(world);
    assert!(
        !message.contains(OTHER_MESSAGE),
        "the other commit's message is there:\n{message}"
    );
}

#[then("the model is asked with an empty commit message")]
fn asked_with_empty_message(world: &mut E2eWorld) {
    let (message, _, _) = change_parts(world);
    assert!(
        message.trim().is_empty(),
        "the commit message is not empty: {message:?}"
    );
}

// ---------------------------------------------------------------- package pieces

/// The package rule of the scenarios; no built-in rule has this id.
const PACKAGE_RULE: &str = "N94";
const PACKAGE_RULE_NAME: &str = "Package rule";
/// The Java sample: a billing folder, and an orders folder a class moves to.
const BILLING_FOLDER: &str = "src/main/java/com/acme/billing";
const BILLING_PACKAGE: &str = "com.acme.billing";
const ORDERS_FOLDER: &str = "src/main/java/com/acme/orders";
const ORDERS_PACKAGE: &str = "com.acme.orders";
const GO_BILLING_FOLDER: &str = "internal/billing";
const PY_BILLING_FOLDER: &str = "src/acme/billing";
const PY_ORDERS_FOLDER: &str = "src/acme/orders";

fn package_rule(language: &str) -> RuleDef {
    RuleDef::new(PACKAGE_RULE, PACKAGE_RULE_NAME, "package", &[language])
}

/// A Java file of `package` with one class `class` of one method `method`.
fn java_class(package: &str, class: &str, method: &str) -> String {
    format!(
        "package {package};\n\npublic class {class} {{\n    public int {method}() {{\n        int value = 1; // mark-{method}\n        return value;\n    }}\n}}\n"
    )
}

/// A Go file of the package billing with one function `name`.
fn go_billing(name: &str) -> String {
    format!(
        "package billing\n\nfunc {name}() int {{\n\tvalue := 1 // mark-{name}\n\treturn value\n}}\n"
    )
}

/// Checks the package pairs are exactly the `(folder path, name)` pairs, each
/// with the package rule.
fn assert_package_pieces(all: &[Pair], expected: &[(&str, &str)], stdout: &str) {
    let found: BTreeSet<(String, String, String)> = all
        .iter()
        .filter(|p| p.scope == "package")
        .map(|p| (p.path.clone(), p.name.clone(), p.id.clone()))
        .collect();
    let wanted: BTreeSet<(String, String, String)> = expected
        .iter()
        .map(|(path, name)| {
            (
                (*path).to_owned(),
                (*name).to_owned(),
                PACKAGE_RULE.to_owned(),
            )
        })
        .collect();
    assert_eq!(found, wanted, "package pairs:\n{stdout}");
}

/// Checks the last commit for real against a stub model and returns the
/// prompt of the package rule: what the model would receive in place of the
/// dry run's listing.
fn package_prompt(world: &mut E2eWorld) -> String {
    rule_prompt(world, PACKAGE_RULE_NAME)
}

/// Runs the check of the last commit against a stub model and returns the
/// prompt of the rule named `rule_name`.
fn rule_prompt(world: &mut E2eWorld, rule_name: &str) -> String {
    super::rule_check::stub(world);
    world.set_env("SMARTSA_MODEL", super::stub_llm::STUB_MODELS[0]);
    world.run(&["--last-commit".to_owned(), "--no-cache".to_owned()]);
    let all = run_text(world);
    let rule = format!("RULE: {rule_name}");
    prompts(world)
        .into_iter()
        .find(|prompt| prompt.contains(&rule))
        .unwrap_or_else(|| panic!("the model was not asked with the rule {rule_name}:\n{all}"))
}

#[given(
    "a git repository with two Java files of the package com.acme.billing in one folder, each holding one class"
)]
fn two_billing_classes(world: &mut E2eWorld) {
    init_repo(world);
    world.write_file(
        &format!("{BILLING_FOLDER}/Invoice.java"),
        &java_class(BILLING_PACKAGE, "Invoice", "total"),
    );
    world.write_file(
        &format!("{BILLING_FOLDER}/Payment.java"),
        &java_class(BILLING_PACKAGE, "Payment", "pay"),
    );
    commit(world, "add the billing classes");
}

#[given("a commit that changes one line inside a method of the first class")]
fn change_first_class(world: &mut E2eWorld) {
    change_method(world, &format!("{BILLING_FOLDER}/Invoice.java"), "total");
    commit(world, "change total");
}

#[then("the model would receive both file names and both class declaration lines")]
fn package_text_has_both(world: &mut E2eWorld) {
    let prompt = package_prompt(world);
    for part in [
        "Invoice.java",
        "Payment.java",
        "public class Invoice {",
        "public class Payment {",
    ] {
        assert!(
            prompt.contains(part),
            "the package prompt has no {part:?}:\n{prompt}"
        );
    }
}

#[given("a git repository with two Go files of the package billing in one folder")]
fn two_go_billing_files(world: &mut E2eWorld) {
    init_repo(world);
    world.write_file(
        &format!("{GO_BILLING_FOLDER}/invoice.go"),
        &go_billing("total"),
    );
    world.write_file(
        &format!("{GO_BILLING_FOLDER}/payment.go"),
        &go_billing("pay"),
    );
    commit(world, "add the billing files");
}

#[given("a commit that deletes one of them")]
fn delete_one(world: &mut E2eWorld) {
    fs::remove_file(world.path().join(format!("{GO_BILLING_FOLDER}/payment.go")))
        .expect("delete the Go file");
    commit(world, "delete payment.go");
}

#[given(
    "a git repository whose last commit only moves a Python file from the folder src/acme/billing to the folder src/acme/orders, with no change to its content"
)]
fn python_rename(world: &mut E2eWorld) {
    init_repo(world);
    write_source(
        world,
        &format!("{PY_BILLING_FOLDER}/invoice.py"),
        &["total"],
    );
    write_source(world, &format!("{PY_BILLING_FOLDER}/order.py"), &["place"]);
    commit(world, "add the billing files");
    fs::create_dir_all(world.path().join(PY_ORDERS_FOLDER)).expect("make the orders folder");
    git(
        world,
        &[
            "mv",
            &format!("{PY_BILLING_FOLDER}/order.py"),
            &format!("{PY_ORDERS_FOLDER}/order.py"),
        ],
    );
    commit(world, "move order.py");
}

#[given(
    "a git repository whose last commit moves a Java file to another folder and changes only its package declaration"
)]
fn java_move(world: &mut E2eWorld) {
    init_repo(world);
    world.write_file(
        &format!("{BILLING_FOLDER}/Invoice.java"),
        &java_class(BILLING_PACKAGE, "Invoice", "total"),
    );
    world.write_file(
        &format!("{BILLING_FOLDER}/Payment.java"),
        &java_class(BILLING_PACKAGE, "Payment", "pay"),
    );
    commit(world, "add the billing classes");
    fs::remove_file(world.path().join(format!("{BILLING_FOLDER}/Invoice.java")))
        .expect("move the Java file away");
    world.write_file(
        &format!("{ORDERS_FOLDER}/Invoice.java"),
        &java_class(ORDERS_PACKAGE, "Invoice", "total"),
    );
    commit(world, "move Invoice to orders");
}

// ------------------------------------------------- excluded file, short form

#[given("a git repository whose settings exclude the files named Generated.java")]
fn excludes_generated_java(world: &mut E2eWorld) {
    init_repo(world);
    world
        .code
        .exclude_paths
        .push("**/Generated.java".to_owned());
}

#[given(
    "a folder of the Java files Invoice.java and Generated.java, and a commit that changes Invoice.java"
)]
fn invoice_and_generated(world: &mut E2eWorld) {
    let invoice = format!("{BILLING_FOLDER}/Invoice.java");
    world.write_file(&invoice, &java_class(BILLING_PACKAGE, "Invoice", "total"));
    world.write_file(
        &format!("{BILLING_FOLDER}/Generated.java"),
        &java_class(BILLING_PACKAGE, "Generated", "make"),
    );
    commit(world, "add the billing classes");
    change_method(world, &invoice, "total");
    commit(world, "change total");
}

#[then("the package piece lists Invoice.java and not Generated.java")]
fn package_lists_invoice_only(world: &mut E2eWorld) {
    let prompt = package_prompt(world);
    assert!(
        prompt.contains("Invoice.java"),
        "Invoice.java is not listed:\n{prompt}"
    );
    assert!(
        !prompt.contains("Generated"),
        "the excluded file is listed:\n{prompt}"
    );
}

const LEDGER_FILE: &str = "src/main/java/com/acme/billing/Ledger.java";
const LARGE_CLASS_RULE: &str = "W01";
const LARGE_CLASS_RULE_NAME: &str = "Large class rule";

/// A Java class `Ledger` of about 300 lines: 12 methods of 22 body lines each.
fn large_ledger() -> String {
    let mut lines = vec![
        "package com.acme.billing;".to_owned(),
        String::new(),
        "public class Ledger {".to_owned(),
    ];
    for member in 1..=12 {
        lines.push(String::new());
        lines.push(format!("    public int step{member}() {{"));
        lines.push(format!(
            "        int value = {member}; // mark-step{member}"
        ));
        lines.extend((1..=21).map(|body| format!("        value += {body};")));
        lines.push("        return value;".to_owned());
        lines.push("    }".to_owned());
    }
    lines.push("}".to_owned());
    format!("{}\n", lines.join("\n"))
}

#[given(
    "a git repository whose last commit changes a method of a Java class of 300 lines with 12 members"
)]
fn large_class_change(world: &mut E2eWorld) {
    init_repo(world);
    world.write_file(LEDGER_FILE, &large_ledger());
    commit(world, "add the ledger");
    change_method(world, LEDGER_FILE, "step5");
    commit(world, "change step5");
}

#[given("a class rule for Java with a size limit of 1 to 200 lines")]
fn class_rule_up_to_200(world: &mut E2eWorld) {
    let mut rule = RuleDef::new(LARGE_CLASS_RULE, LARGE_CLASS_RULE_NAME, "class", &["java"]);
    rule.lines = Some((1, 200));
    world.code.rules.push(rule);
}

#[then("the output pairs the class with the rule, marked as a short form")]
fn class_paired_short(world: &mut E2eWorld) {
    let stdout = world.output().stdout.clone();
    let lines = read(world, LEDGER_FILE).lines().count();
    assert!(lines >= 250, "the class has only {lines} lines");
    let marked = stdout.lines().any(|line| {
        let parts: Vec<&str> = line.split_whitespace().collect();
        parts.get(1..4) == Some(&["class", "Ledger", LARGE_CLASS_RULE][..])
            && line.trim_end().ends_with("(short form)")
    });
    assert!(
        marked,
        "no short-form pair of Ledger: {:?}",
        run_text(world)
    );
}

#[then(
    "the model would receive the class declaration line and the first line of each member, each with its file line number"
)]
fn short_form_prompt(world: &mut E2eWorld) {
    let text = read(world, LEDGER_FILE);
    let prompt = rule_prompt(world, LARGE_CLASS_RULE_NAME);
    let short: Vec<(usize, &str)> = text
        .lines()
        .enumerate()
        .filter(|(_, line)| line.starts_with("public class") || line.starts_with("    public int"))
        .map(|(index, line)| (index + 1, line))
        .collect();
    assert_eq!(short.len(), 13, "the sample's short form");
    for (number, line) in short {
        assert!(
            prompt.contains(&format!("{number} | {line}")),
            "no line {number} {line:?}:\n{prompt}"
        );
    }
    assert!(
        !prompt.contains("value += 1;"),
        "a member body is in the prompt:\n{prompt}"
    );
}
