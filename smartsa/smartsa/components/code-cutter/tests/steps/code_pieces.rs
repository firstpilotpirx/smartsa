//! Steps of the code-pieces capability for the code cutter. The invented file
//! texts and every field name live here, never in the `.feature` files.

use cucumber::gherkin::Step;
use cucumber::{given, then, when};

use super::world::CutWorld;

const JAVA_SHOP: &str = "\
class Shop {
    int total(int a) {
        return a + 1;
    }

    int refund(int a) {
        return a - 1;
    }
}
";

const GO_SHOP: &str = "\
package shop

func Total(a int) int {
\treturn a + 1
}

func Refund(a int) int {
\treturn a - 1
}
";

const RUST_SHOP: &str = "\
fn total(a: i32) -> i32 {
    a + 1
}

fn refund(a: i32) -> i32 {
    a - 1
}
";

const PYTHON_SHOP: &str = "\
def total(a):
    return a + 1


def refund(a):
    return a - 1
";

const TYPESCRIPT_SHOP: &str = "\
export function total(a: number): number {
  return a + 1;
}

export function refund(a: number): number {
  return a - 1;
}
";

const GO_TOTAL_ONLY: &str = "\
package shop

func Total(a int) int {
\treturn a + 1
}
";

const RUST_TOTAL_ONLY: &str = "\
fn total(a: i32) -> i32 {
    a + 1
}
";

const KOTLIN_MAIN: &str = "\
fun main() {
    println(\"shop\")
}
";

const PYTHON_LONG: &str = "\
def first(a):
    b = a + 1
    c = b + 1
    d = c + 1
    e = d + 1
    f = e + 1
    return f


def second(a):
    b = a * 2
    c = b * 2
    d = c * 2
    e = d * 2
    f = e * 2
    g = f * 2
    h = g * 2
    i = h * 2
    j = i * 2
    k = j * 2
    return k
";

const PYTHON_NESTED: &str = "\
def outer(a):
    def inner(b):
        return b + 1
    return inner(a)
";

const JAVA_ANNOTATED: &str = "\
class Repo {
    /**
     * Finds the user.
     */
    @Cacheable
    User findUser(String id) {
        return load(id);
    }
}
";

const MARKDOWN_README: &str = "\
# Shop

A fake shop.
";

const YAML_APP: &str = "\
name: shop
replicas: 2
image: example/shop:1.0.0
port: 8080
env: test
owner: team-a
";

/// Config files read by their extension, each with one changed line.
const BY_EXTENSION: [(&str, &str); 6] = [
    ("Cargo.toml", "[package]\nname = \"shop\"\n"),
    ("deploy/app.yaml", YAML_APP),
    ("package.json", "{\n  \"name\": \"shop\"\n}\n"),
    (
        "pom.xml",
        "<project>\n  <artifactId>shop</artifactId>\n</project>\n",
    ),
    ("app/build.gradle.kts", "plugins {\n    java\n}\n"),
    ("db/V1__init.sql", "CREATE TABLE shop (\n  id INT\n);\n"),
];

/// Config files read by their name, each with one changed line.
const BY_NAME: [(&str, &str); 4] = [
    ("Dockerfile", "FROM example/base:1.0\nUSER app\n"),
    ("Dockerfile.worker", "FROM example/base:1.0\nUSER worker\n"),
    ("Containerfile", "FROM example/base:1.0\nUSER app\n"),
    ("go.mod", "module example.com/shop\n\ngo 1.22\n"),
];

/// Each file with two methods, and a line inside its first method.
const TWO_METHODS: [(&str, &str, u32); 5] = [
    ("src/Shop.java", JAVA_SHOP, 3),
    ("src/shop.go", GO_SHOP, 4),
    ("src/shop.rs", RUST_SHOP, 2),
    ("src/shop.py", PYTHON_SHOP, 2),
    ("src/shop.ts", TYPESCRIPT_SHOP, 2),
];

/// The name of the second method of every file of `TWO_METHODS`.
const SECOND_METHOD: &str = "refund";

// ---- Given: the changed code ----

#[given("a git repository whose last commit changes a Kotlin file and a Go file")]
fn kotlin_and_go(world: &mut CutWorld) {
    world.add_file("src/Main.kt", KOTLIN_MAIN, vec![2]);
    world.add_file("src/shop.go", GO_SHOP, vec![4]);
}

#[given("a git repository whose last commit changes a Markdown file and a YAML file")]
fn markdown_and_yaml(world: &mut CutWorld) {
    world.add_file("README.md", MARKDOWN_README, vec![3]);
    world.add_file("deploy/app.yaml", YAML_APP, vec![2]);
}

#[given(
    "a git repository whose last commit changes one config file of each language found by its extension"
)]
fn config_by_extension(world: &mut CutWorld) {
    for (path, text) in BY_EXTENSION {
        world.add_file(path, text, vec![1]);
    }
}

#[given(
    "a git repository whose last commit changes a Dockerfile, a Dockerfile named for its worker stage, a Containerfile and a Go module file"
)]
fn config_by_name(world: &mut CutWorld) {
    for (path, text) in BY_NAME {
        world.add_file(path, text, vec![1]);
    }
}

#[given(expr = "a git repository whose last commit changes lines {int} to {int} of a YAML file")]
fn yaml_lines(world: &mut CutWorld, from: u32, to: u32) {
    world.add_file("deploy/app.yaml", YAML_APP, (from..=to).collect());
}

#[given(
    "a git repository with one Java, Go, Rust, Python and TypeScript file, each with two methods"
)]
fn five_languages(world: &mut CutWorld) {
    for (path, text, _) in TWO_METHODS {
        world.add_file(path, text, Vec::new());
    }
}

#[given("a commit that changes one line inside the first method of each file")]
fn first_method_changed(world: &mut CutWorld) {
    for file in &mut world.files {
        let (_, _, line) = TWO_METHODS
            .iter()
            .find(|(path, _, _)| *path == file.path)
            .expect("a file with two methods");
        file.changed_lines = vec![*line];
        file.before_text = Some(before_commit(&file.text, *line));
    }
}

/// `text` with line `changed` as it was before the commit: `+ 1` read `+ 2`.
fn before_commit(text: &str, changed: u32) -> String {
    text.lines()
        .zip(1..)
        .map(|(line, number)| {
            if number == changed {
                line.replace(OLD_ADDEND.0, OLD_ADDEND.1)
            } else {
                line.to_owned()
            }
        })
        .map(|line| line + "\n")
        .collect()
}

/// The addend of the first method after and before the commit.
const OLD_ADDEND: (&str, &str) = ("+ 1", "+ 2");

#[given(
    "a git repository whose last commit adds a new Go method to a file that already has another method"
)]
fn go_new_method(world: &mut CutWorld) {
    world.add_file("src/shop.go", GO_SHOP, (6..=9).collect());
    world.files[0].before_text = Some(GO_TOTAL_ONLY.to_owned());
}

#[given("a git repository with one tracked Rust file of one function")]
fn rust_one_function(world: &mut CutWorld) {
    world.add_file("src/shop.rs", RUST_TOTAL_ONLY, Vec::new());
    world.files[0].before_text = Some(RUST_TOTAL_ONLY.to_owned());
}

#[given("a git repository whose last commit changes one line inside a method of a Java class")]
fn java_class(world: &mut CutWorld) {
    world.add_file("src/Shop.java", JAVA_SHOP, vec![3]);
}

#[given(
    expr = "a git repository whose last commit changes lines {int} to {int} and line {int} of a Python file"
)]
fn python_lines(world: &mut CutWorld, from: u32, to: u32, single: u32) {
    let mut lines: Vec<u32> = (from..=to).collect();
    lines.push(single);
    world.add_file("src/steps.py", PYTHON_LONG, lines);
}

#[given(
    "a git repository whose last commit changes a line inside a Python function nested in another function"
)]
fn python_nested(world: &mut CutWorld) {
    world.add_file("src/nested.py", PYTHON_NESTED, vec![3]);
}

#[given(
    "a git repository whose last commit changes a Java method that has a doc comment and an annotation above it"
)]
fn java_annotated(world: &mut CutWorld) {
    world.add_file("src/Repo.java", JAVA_ANNOTATED, vec![7]);
}

#[given("a git repository with one tracked Rust file of two functions")]
fn rust_file(world: &mut CutWorld) {
    world.add_file("src/shop.rs", RUST_SHOP, Vec::new());
}

// ---- When: the dry run ----

#[when("the user asks for a dry run of the last commit")]
fn last_commit(world: &mut CutWorld) {
    world.cut();
}

#[when("the user asks for a dry run of every file")]
fn every_file(world: &mut CutWorld) {
    for file in &mut world.files {
        file.whole_file = true;
    }
    world.cut();
}

// ---- Then: the pieces ----

#[then(expr = "the output lists only pieces of the {word} file")]
fn only_pieces_of(world: &mut CutWorld, language: String) {
    let extension = match language.as_str() {
        "Go" => ".go",
        "Kotlin" => ".kt",
        other => panic!("no fixture file of {other}"),
    };
    let pieces = world.pieces();
    assert!(!pieces.is_empty(), "no piece at all");
    let others: Vec<&str> = pieces
        .iter()
        .map(|p| p.path.as_str())
        .filter(|path| !path.ends_with(extension))
        .collect();
    assert!(others.is_empty(), "pieces of other files: {others:?}");
}

#[then("the output lists the file piece of the YAML file")]
fn file_piece_of_yaml(world: &mut CutWorld) {
    let files = world.of_scope("file");
    assert!(
        files
            .iter()
            .any(|p| p.path == "deploy/app.yaml" && p.language == "yaml"),
        "no YAML file piece in {files:#?}"
    );
}

#[then(expr = "the output lists pieces of {int} file")]
fn pieces_of_files(world: &mut CutWorld, count: usize) {
    let mut paths: Vec<&str> = world.pieces().iter().map(|p| p.path.as_str()).collect();
    paths.sort_unstable();
    paths.dedup();
    assert_eq!(paths.len(), count, "{paths:?}");
}

#[then("the output lists these file pieces with their config language:")]
fn config_file_pieces(world: &mut CutWorld, step: &Step) {
    let table = step.table.as_ref().expect("a table of file pieces");
    let files = world.of_scope("file");
    for row in table.rows.iter().skip(1) {
        let (path, language) = (&row[0], &row[1]);
        assert!(
            files
                .iter()
                .any(|p| &p.path == path && &p.language == language && p.first_line == 1),
            "no file piece of {path} in {language} in {files:#?}"
        );
    }
    assert_eq!(files.len(), table.rows.len() - 1, "{files:#?}");
}

#[then(expr = "the output lists a diff piece {string} of lines {int} to {int}")]
fn named_diff_piece(world: &mut CutWorld, name: String, first: u32, last: u32) {
    let found = world.of_scope("diff");
    assert!(
        found
            .iter()
            .any(|p| p.name == name && p.first_line == first && p.last_line == last),
        "no diff piece {name} from {first} to {last} in {found:#?}"
    );
}

#[then("the output lists no method piece and no class piece")]
fn no_unit_piece(world: &mut CutWorld) {
    let units: Vec<_> = world
        .pieces()
        .iter()
        .filter(|p| p.scope == "method" || p.scope == "class")
        .collect();
    assert!(units.is_empty(), "{units:#?}");
}

#[then(expr = "the output lists these {word} pieces from their first line to their last line:")]
fn unit_pieces(world: &mut CutWorld, scope: String, step: &Step) {
    let table = step.table.as_ref().expect("a table of pieces");
    let methods = world.of_scope(&scope);
    for row in table.rows.iter().skip(1) {
        let (path, name) = (&row[0], &row[1]);
        let first: u32 = row[2].parse().expect("a first line");
        let last: u32 = row[3].parse().expect("a last line");
        assert!(
            methods.iter().any(|p| &p.path == path
                && &p.name == name
                && p.first_line == first
                && p.last_line == last),
            "no method piece {name} of {path} from {first} to {last} in {methods:#?}"
        );
    }
}

#[then("each change piece holds its method's code before the commit")]
fn change_pieces_hold_old_code(world: &mut CutWorld) {
    let changes = world.of_scope("change");
    assert!(!changes.is_empty(), "no change piece");
    for piece in changes {
        let before = piece
            .before
            .as_ref()
            .unwrap_or_else(|| panic!("no code before in {piece:#?}"));
        assert!(
            before.text.contains(OLD_ADDEND.1) && !before.text.contains(OLD_ADDEND.0),
            "not the old method in {piece:#?}"
        );
        assert_eq!(before.first_line, piece.first_line, "{piece:#?}");
        assert!(piece.text.contains(OLD_ADDEND.0), "{piece:#?}");
    }
}

#[then("the output lists no change piece of a second method")]
fn no_second_change(world: &mut CutWorld) {
    let second: Vec<_> = world
        .of_scope("change")
        .into_iter()
        .filter(|p| p.name.eq_ignore_ascii_case(SECOND_METHOD))
        .collect();
    assert!(second.is_empty(), "second methods listed: {second:#?}");
}

#[then("the output lists no change piece")]
fn no_change_piece(world: &mut CutWorld) {
    let found = world.of_scope("change");
    assert!(found.is_empty(), "{found:#?}");
}

#[then("the output lists no second method")]
fn no_second_method(world: &mut CutWorld) {
    let second: Vec<_> = world
        .of_scope("method")
        .into_iter()
        .filter(|p| p.name.eq_ignore_ascii_case(SECOND_METHOD))
        .collect();
    assert!(second.is_empty(), "second methods listed: {second:#?}");
}

#[then(expr = "the output lists the {word} piece {string} from line {int} to line {int}")]
fn piece_of_scope(world: &mut CutWorld, scope: String, name: String, first: u32, last: u32) {
    let found = world.of_scope(&scope);
    assert!(
        found
            .iter()
            .any(|p| p.name == name && p.first_line == first && p.last_line == last),
        "no {scope} piece {name} from {first} to {last} in {found:#?}"
    );
}

#[then(expr = "the output lists a diff piece of lines {int} to {int}")]
fn diff_piece(world: &mut CutWorld, first: u32, last: u32) {
    let found = world.of_scope("diff");
    assert!(
        found
            .iter()
            .any(|p| p.first_line == first && p.last_line == last),
        "no diff piece from {first} to {last} in {found:#?}"
    );
}

#[then("the output lists no other diff piece")]
fn no_other_diff_piece(world: &mut CutWorld) {
    let found = world.of_scope("diff");
    assert_eq!(found.len(), 2, "{found:#?}");
}

#[then("the output lists no diff piece")]
fn no_diff_piece(world: &mut CutWorld) {
    let found = world.of_scope("diff");
    assert!(found.is_empty(), "{found:#?}");
}

#[then(expr = "the output lists the outer function {string} as the only method piece")]
fn only_method(world: &mut CutWorld, name: String) {
    let names: Vec<&str> = world
        .of_scope("method")
        .iter()
        .map(|p| p.name.as_str())
        .collect();
    assert_eq!(names, [name.as_str()]);
}

#[then(expr = "the method piece {string} starts at line {int}, the first line of its doc comment")]
fn starts_at_doc_comment(world: &mut CutWorld, name: String, line: u32) {
    let piece = world
        .of_scope("method")
        .into_iter()
        .find(|p| p.name == name)
        .unwrap_or_else(|| panic!("no method piece {name}"));
    assert_eq!(piece.first_line, line);
    assert!(
        piece.text.trim_start().starts_with("/**"),
        "the piece does not start with the doc comment: {:?}",
        piece.text
    );
}
