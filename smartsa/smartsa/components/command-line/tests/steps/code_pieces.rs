//! Steps of the code-pieces capability on the command line: the dry run
//! over fake changed code from the fixture.

use cucumber::{given, then, when};

use super::world::CliWorld;

const ESCAPE: &str = "\u{1b}[";
const METHOD: (&str, &str, &str) = ("src/billing/invoice.go", "TotalFor", "12-30");

/// Adds fixture lines, starting a valid settings file when there is none.
fn add_lines(world: &mut CliWorld, lines: &str) {
    let fixture = world
        .fixture
        .get_or_insert_with(|| "base: main\nbase_origin: default\n".to_owned());
    fixture.push_str(lines);
}

/// The output with its colour codes removed.
fn plain(text: &str) -> String {
    let mut out = String::new();
    let mut rest = text;
    while let Some(start) = rest.find(ESCAPE) {
        out.push_str(&rest[..start]);
        let after = &rest[start + ESCAPE.len()..];
        let end = after.find('m').map_or(after.len(), |i| i + 1);
        rest = &after[end..];
    }
    out.push_str(rest);
    out
}

fn counted(count: u32, word: &str) -> String {
    if count == 1 {
        format!("{count} {word}")
    } else {
        format!("{count} {word}s")
    }
}

#[given("a git repository whose last commit changes one Go method")]
fn one_go_method(world: &mut CliWorld) {
    let (path, name, _) = METHOD;
    add_lines(
        world,
        &format!(
            "piece: {path} | go | diff | {name} | 15 | 15\n\
             piece: {path} | go | method | {name} | 12 | 30\n\
             piece: {path} | go | class | Invoice | 5 | 35\n\
             piece: {path} | go | file | invoice.go | 1 | 40\n\
             folder: src/billing | billing | invoice.go\n"
        ),
    );
}

/// The Java folder of the package, class change and short form scenarios.
const JAVA_FOLDER: &str = "src/main/java/com/acme/billing";
/// Its package name.
const JAVA_PACKAGE: &str = "com.acme.billing";
/// The rules of the Java scenarios: id and name.
const PACKAGE_RULE: (&str, &str) = ("N04", "Package name says what it holds");
const CLASS_CHANGE_RULE: (&str, &str) = ("C05", "Class change keeps its name true");
const CHANGE_RULE: (&str, &str) = ("V01", "Change keeps the method's promise");
const CLASS_RULE: (&str, &str) = ("N03", "Class name says what it does");

#[given("a git repository whose settings exclude the files named Generated.java")]
fn excludes_generated(world: &mut CliWorld) {
    add_lines(world, "exclude: **/Generated.java\n");
}

#[given(
    "a folder of the Java files Invoice.java and Generated.java, and a commit that changes Invoice.java"
)]
fn invoice_and_generated(world: &mut CliWorld) {
    add_lines(
        world,
        &format!(
            "piece: {JAVA_FOLDER}/Invoice.java | java | method | total | 12 | 20\n\
             folder: {JAVA_FOLDER} | {JAVA_PACKAGE} | Generated.java, Invoice.java\n"
        ),
    );
}

#[given("a git repository whose last commit changes one line inside a method of a Java class")]
fn java_class_change(world: &mut CliWorld) {
    let path = format!("{JAVA_FOLDER}/Invoice.java");
    add_lines(
        world,
        &format!(
            "piece: {path} | java | diff | total | 15 | 15\n\
             piece: {path} | java | method | total | 12 | 20\n\
             piece: {path} | java | change | total | 12 | 20\n\
             piece: {path} | java | class | Invoice | 3 | 40\n\
             piece: {path} | java | class_change | Invoice | 3 | 40\n\
             piece: {path} | java | file | Invoice.java | 1 | 41\n\
             folder: {JAVA_FOLDER} | {JAVA_PACKAGE} | Invoice.java\n"
        ),
    );
}

#[given(
    "a git repository whose last commit changes a method of a Java class of 300 lines with 12 members"
)]
fn large_java_class(world: &mut CliWorld) {
    let path = format!("{JAVA_FOLDER}/Ledger.java");
    add_lines(
        world,
        &format!(
            "piece: {path} | java | method | post | 40 | 60\n\
             piece: {path} | java | class | Ledger | 1 | 300\n\
             short: {path} | Ledger | 13\n\
             folder: {JAVA_FOLDER} | {JAVA_PACKAGE} | Ledger.java\n"
        ),
    );
}

#[given("a class rule for Java with a size limit of 1 to 200 lines")]
fn class_rule_with_limit(world: &mut CliWorld) {
    let (id, name) = CLASS_RULE;
    world.rules = vec![id.into()];
    add_lines(
        world,
        &format!("rule: {id} | class | 1 | {name}\nrule_lines: {id} | 1 | 200\n"),
    );
}

#[when(
    regex = r"^the user asks for a dry run of the last commit with (a package rule for Java|a class change rule and a change rule for Java)$"
)]
fn dry_run_with_java_rules(world: &mut CliWorld, rules: String) {
    let chosen = if rules == "a package rule for Java" {
        vec![(PACKAGE_RULE, "package")]
    } else {
        vec![(CLASS_CHANGE_RULE, "class_change"), (CHANGE_RULE, "change")]
    };
    for ((id, name), scope) in chosen {
        world.rules.push(id.into());
        add_lines(world, &format!("rule: {id} | {scope} | 1 | {name}\n"));
    }
    world.run(&["--dry-run", "--last-commit"]);
}

/// The pair lines right under the line `path`, up to the next path line,
/// each as its first four words (range, scope, name, rule id) joined by one
/// space.
fn pair_heads(output: &str, path: &str) -> Vec<String> {
    let lines: Vec<&str> = output.lines().collect();
    let at = lines
        .iter()
        .position(|line| *line == path)
        .unwrap_or_else(|| panic!("no line {path:?} in:\n{output}"));
    lines[at + 1..]
        .iter()
        .take_while(|line| line.starts_with(' '))
        .map(|line| {
            line.split_whitespace()
                .take(4)
                .collect::<Vec<_>>()
                .join(" ")
        })
        .collect()
}

/// The pair heads under `path` with the rule `id`.
fn heads_with(output: &str, path: &str, id: &str) -> Vec<String> {
    pair_heads(output, path)
        .into_iter()
        .filter(|head| head.ends_with(&format!(" {id}")))
        .collect()
}

#[then("the package piece lists Invoice.java and not Generated.java")]
fn package_lists_invoice_only(world: &mut CliWorld) {
    // The fake package piece has one line per file it lists, so a piece of
    // Invoice.java alone is one line long.
    let output = plain(&world.stdout);
    let (id, _) = PACKAGE_RULE;
    assert_eq!(
        pair_heads(&output, &format!("{JAVA_FOLDER}/")),
        [format!("1 package {JAVA_PACKAGE} {id}")],
        "{output}"
    );
}

#[then("the output lists a class change piece of the class with the class change rule")]
fn lists_class_change(world: &mut CliWorld) {
    let output = plain(&world.stdout);
    let (id, _) = CLASS_CHANGE_RULE;
    assert_eq!(
        heads_with(&output, &format!("{JAVA_FOLDER}/Invoice.java"), id),
        [format!("3-40 class_change Invoice {id}")],
        "{output}"
    );
}

#[then("the output lists a change piece of the method only with the change rule")]
fn lists_change_only(world: &mut CliWorld) {
    let output = plain(&world.stdout);
    let (id, _) = CHANGE_RULE;
    assert_eq!(
        heads_with(&output, &format!("{JAVA_FOLDER}/Invoice.java"), id),
        [format!("12-20 change total {id}")],
        "{output}"
    );
}

#[then("the output pairs the class with the rule, marked as a short form")]
fn pairs_short_form(world: &mut CliWorld) {
    let output = plain(&world.stdout);
    let (id, name) = CLASS_RULE;
    let path = format!("{JAVA_FOLDER}/Ledger.java");
    let lines: Vec<&str> = output.lines().collect();
    let at = lines
        .iter()
        .position(|line| *line == path)
        .unwrap_or_else(|| panic!("no line {path:?} in:\n{output}"));
    let line = lines
        .get(at + 1..)
        .unwrap_or_default()
        .iter()
        .find(|line| line.contains(id))
        .unwrap_or_else(|| panic!("no pair with {id} in:\n{output}"));
    let words: Vec<&str> = line.split_whitespace().collect();
    assert_eq!(
        words.get(..4),
        Some(&["1-300", "class", "Ledger", id][..]),
        "{output}"
    );
    assert!(
        line.ends_with(&format!("{name}  (short form)")),
        "{line:?} has no short-form mark:\n{output}"
    );
}

#[given("a git repository with no uncommitted changes")]
fn no_changes(world: &mut CliWorld) {
    add_lines(world, "");
}

#[given(expr = "two method rules for Go that fit it, the second with {int} votes")]
fn two_rules(world: &mut CliWorld, votes: u32) {
    world.rules = vec!["N01".into(), "D01".into()];
    add_lines(
        world,
        &format!(
            "rule: N01 | method | 1 | Query method with a side effect\n\
             rule: D01 | method | {votes} | Doc comment does not match the code\n"
        ),
    );
}

/// The Go test of the no-pair scenarios: its path, name and line range.
pub const LONE_TEST: (&str, &str, &str) = ("billing/invoice_test.go", "TestTotal", "3-7");
/// The two-file rule of the no-pair scenarios.
const PAIR_RULE: (&str, &str) = ("T90", "Test does not check its method's result");

#[given("a git repository with a Go test file and no Go file of the same name")]
fn lone_go_test(world: &mut CliWorld) {
    let (path, name, _) = LONE_TEST;
    add_lines(
        world,
        &format!("piece: {path} | go | method | {name} | 3 | 7\n"),
    );
}

#[given("a two-file rule for Go that fits its test")]
fn two_file_rule(world: &mut CliWorld) {
    let (id, name) = PAIR_RULE;
    world.rules = vec![id.into()];
    add_lines(
        world,
        &format!("rule: {id} | method | 1 | {name} | tested_code\n"),
    );
}

/// The Go test of the own-layout scenario: its path, name and line range.
const SPEC_TEST: (&str, &str, &str) = ("spec/invoice_test.go", "TestTotal", "3-7");
/// Its tested method in the sibling impl folder: path, name and line range.
const IMPL_METHOD: (&str, &str, &str) = ("impl/invoice.go", "Total", "22-30");

#[given(
    "a git repository with a Go test file in a folder named spec and its source file of the same stem in a sibling folder named impl"
)]
fn spec_and_impl(world: &mut CliWorld) {
    let (test, test_name, _) = SPEC_TEST;
    let (path, name, _) = IMPL_METHOD;
    add_lines(
        world,
        &format!(
            "piece: {test} | go | method | {test_name} | 3 | 7\n\
             file: {path}\n\
             tested: {test} | {test_name} | {path} | {name} | 22 | 30\n"
        ),
    );
}

#[given("a two-file rule for Go whose pair paths name the sibling impl folder")]
fn own_layout_rule(world: &mut CliWorld) {
    let (id, name) = PAIR_RULE;
    world.rules = vec![id.into()];
    add_lines(
        world,
        &format!(
            "rule: {id} | method | 1 | {name} | tested_code | {{dir}}/../impl/{{stem}}.{{ext}}\n"
        ),
    );
}

#[then("the test is listed with the tested method of the impl folder as its pair")]
fn listed_with_impl_pair(world: &mut CliWorld) {
    let (test, test_name, range) = SPEC_TEST;
    let (path, name, pair_range) = IMPL_METHOD;
    let output = plain(&world.stdout);
    let lines: Vec<&str> = output.lines().collect();
    let at = lines
        .iter()
        .position(|line| *line == test)
        .unwrap_or_else(|| panic!("no line {test:?} in:\n{output}"));
    let words: Vec<&str> = lines
        .get(at + 1)
        .copied()
        .unwrap_or_default()
        .split_whitespace()
        .collect();
    assert_eq!(
        words.get(..3),
        Some(&[range, "method", test_name][..]),
        "{output}"
    );
    assert_eq!(
        lines.get(at + 2).copied().unwrap_or_default().trim(),
        format!("↳ pair {path}  {pair_range}  {name}"),
        "{output}"
    );
}

#[when("the user asks for a dry run of every file")]
fn dry_run_every_file(world: &mut CliWorld) {
    world.run(&["--dry-run", "--all"]);
}

#[then("the output lists the test with the rule and a mark that no pair was found")]
fn lists_the_test_with_no_pair_mark(world: &mut CliWorld) {
    let (path, name, range) = LONE_TEST;
    let (id, rule_name) = PAIR_RULE;
    let output = plain(&world.stdout);
    let lines: Vec<&str> = output.lines().collect();
    let at = lines
        .iter()
        .position(|line| *line == path)
        .unwrap_or_else(|| panic!("no line {path:?} in:\n{output}"));
    let line = lines.get(at + 1).copied().unwrap_or_default();
    let words: Vec<&str> = line.split_whitespace().collect();
    assert_eq!(
        words.get(..4),
        Some(&[range, "method", name, id][..]),
        "{output}"
    );
    assert!(
        line.ends_with(&format!("{rule_name}  (no pair: no pair file)")),
        "{line:?} has no no-pair mark:\n{output}"
    );
}

#[then("the summary line counts no pair and no model call for it")]
fn summary_counts_no_pair(world: &mut CliWorld) {
    let output = plain(&world.stdout);
    let last = output.lines().last().unwrap_or_default();
    assert!(
        last.starts_with("0 pairs · 0 model calls · "),
        "{last:?}:\n{output}"
    );
}

#[when("the user asks for a dry run of the last commit")]
fn dry_run_last_commit(world: &mut CliWorld) {
    world.run(&["--dry-run", "--last-commit"]);
}

#[when("the user asks for a dry run of the uncommitted changes")]
fn dry_run_uncommitted(world: &mut CliWorld) {
    world.run(&["--dry-run", "--uncommitted"]);
}

#[when("the user asks for a dry run of the last commit with the output sent to a file")]
fn dry_run_piped(world: &mut CliWorld) {
    world.run(&["--dry-run", "--last-commit"]);
}

#[when(
    "the user asks for a dry run of the last commit with colour set to always and the output sent to a file"
)]
fn dry_run_forced_colour(world: &mut CliWorld) {
    world.run(&["--dry-run", "--last-commit", "--color", "always"]);
}

#[then(
    "the output lists the file path, then one line per rule with the method's line range and name"
)]
fn lists_the_pairs(world: &mut CliWorld) {
    let (path, name, range) = METHOD;
    let output = plain(&world.stdout);
    let lines: Vec<&str> = output.lines().collect();
    let at = lines
        .iter()
        .position(|line| *line == path)
        .unwrap_or_else(|| panic!("no line {path:?} in:\n{output}"));
    assert!(lines.len() > at + 2, "{output}");
    for (line, id) in lines[at + 1..].iter().zip(["N01", "D01"]) {
        let words: Vec<&str> = line.split_whitespace().collect();
        assert_eq!(&words[..4], [range, "method", name, id], "{output}");
    }
}

#[then(
    expr = "the summary line reads {int} pairs, {int} model calls, {int} piece(s) and {int} file(s)"
)]
fn summary_line(world: &mut CliWorld, pairs: u32, calls: u32, pieces: u32, files: u32) {
    let expected = format!(
        "{} · {} · {} · {}",
        counted(pairs, "pair"),
        counted(calls, "model call"),
        counted(pieces, "piece"),
        counted(files, "file"),
    );
    let output = plain(&world.stdout);
    assert_eq!(output.lines().last(), Some(expected.as_str()), "{output}");
}

#[then("the output holds no colour codes")]
fn no_colour(world: &mut CliWorld) {
    assert!(!world.stdout.is_empty(), "the output is empty");
    assert!(!world.stdout.contains(ESCAPE), "{:?}", world.stdout);
}

#[then("the output holds colour codes")]
fn colour(world: &mut CliWorld) {
    assert!(world.stdout.contains(ESCAPE), "{:?}", world.stdout);
}
