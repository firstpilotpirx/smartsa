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
    }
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

#[then("the output lists these method pieces from their first line to their last line:")]
fn method_pieces(world: &mut CutWorld, step: &Step) {
    let table = step.table.as_ref().expect("a table of method pieces");
    let methods = world.of_scope("method");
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
