use super::CutPieces;
use crate::core::application::unit_parser::UnitParser;
use crate::core::domain::changed_file::ChangedFile;
use crate::core::domain::code_unit::{CodeUnit, UnitKind};
use crate::core::domain::language::Language;
use crate::core::domain::piece::Piece;
use crate::core::domain::scope::Scope;

mockall::mock! {
    Parser {}
    impl UnitParser for Parser {
        fn units(&self, language: Language, text: &str) -> Vec<CodeUnit>;
    }
}

const TEXT: &str = "l1\nl2\nl3\nl4\nl5\nl6\nl7\nl8\nl9\nl10\n";

/// A unit of lines `start..=end`; its byte range nests as its lines do.
fn unit(kind: UnitKind, name: &str, start: u32, end: u32) -> CodeUnit {
    let start_byte = usize::try_from(start).unwrap() * 100;
    let end_byte = usize::try_from(end).unwrap() * 100 + 99;
    CodeUnit {
        kind,
        node_kind: "node".into(),
        name: name.into(),
        start_line: start,
        end_line: end,
        start_byte,
        end_byte,
    }
}

fn method(name: &str, start: u32, end: u32) -> CodeUnit {
    unit(UnitKind::Method, name, start, end)
}

fn class(name: &str, start: u32, end: u32) -> CodeUnit {
    unit(UnitKind::Class, name, start, end)
}

fn file(path: &str, changed_lines: Vec<u32>) -> ChangedFile {
    ChangedFile {
        path: path.into(),
        text: TEXT.into(),
        changed_lines,
        whole_file: false,
    }
}

fn cut_with(units: Vec<CodeUnit>, files: &[ChangedFile]) -> Vec<Piece> {
    let mut parser = MockParser::new();
    parser.expect_units().returning(move |_, _| units.clone());
    CutPieces::new(Box::new(parser)).cut(files)
}

/// `(name, first line, last line)` of the pieces of `scope`.
fn spans(pieces: &[Piece], scope: Scope) -> Vec<(String, u32, u32)> {
    pieces
        .iter()
        .filter(|p| p.scope == scope)
        .map(|p| (p.name.clone(), p.first_line, p.last_line))
        .collect()
}

fn span(name: &str, first: u32, last: u32) -> (String, u32, u32) {
    (name.to_owned(), first, last)
}

#[test]
fn a_file_of_another_language_gives_no_piece() {
    let mut parser = MockParser::new();
    parser.expect_units().never();
    let pieces = CutPieces::new(Box::new(parser)).cut(&[file("src/Main.kt", vec![2])]);
    assert!(pieces.is_empty(), "{pieces:?}");
}

#[test]
fn the_parser_gets_the_language_and_text_of_the_file() {
    let mut parser = MockParser::new();
    parser
        .expect_units()
        .withf(|language, text| *language == Language::Python && text == TEXT)
        .times(1)
        .returning(|_, _| Vec::new());
    let pieces = CutPieces::new(Box::new(parser)).cut(&[file("app/shop.py", vec![2])]);
    assert_ne!(pieces, Vec::new());
}

#[test]
fn the_outermost_method_is_a_piece_and_a_nested_one_is_not() {
    let pieces = cut_with(
        vec![method("outer", 2, 6), method("inner", 3, 4)],
        &[file("app/shop.py", vec![4])],
    );
    assert_eq!(spans(&pieces, Scope::Method), [span("outer", 2, 6)]);
    let outer = pieces.iter().find(|p| p.scope == Scope::Method).unwrap();
    assert_eq!(outer.text, "l2\nl3\nl4\nl5\nl6");
    assert_eq!(outer.changed_lines, [4]);
    assert_eq!(outer.path, "app/shop.py");
    assert_eq!(outer.language, Language::Python);
}

#[test]
fn a_method_without_a_changed_line_is_no_piece() {
    let pieces = cut_with(
        vec![method("first", 1, 3), method("second", 5, 7)],
        &[file("cmd/shop.go", vec![6])],
    );
    assert_eq!(spans(&pieces, Scope::Method), [span("second", 5, 7)]);
}

#[test]
fn the_outermost_class_is_a_piece_and_a_nested_one_is_not() {
    let pieces = cut_with(
        vec![
            class("Outer", 1, 9),
            class("Inner", 3, 5),
            method("run", 4, 4),
        ],
        &[file("src/Shop.java", vec![4])],
    );
    assert_eq!(spans(&pieces, Scope::Class), [span("Outer", 1, 9)]);
    assert_eq!(spans(&pieces, Scope::Method), [span("run", 4, 4)]);
}

#[test]
fn a_class_inside_a_method_is_no_class_piece() {
    let pieces = cut_with(
        vec![method("build", 1, 5), class("Local", 2, 3)],
        &[file("src/Shop.java", vec![2])],
    );
    assert!(spans(&pieces, Scope::Class).is_empty(), "{pieces:?}");
}

#[test]
fn the_file_piece_covers_every_line_and_has_the_base_name() {
    let pieces = cut_with(Vec::new(), &[file("app/shop/cart.py", vec![3])]);
    assert_eq!(spans(&pieces, Scope::File), [span("cart.py", 1, 10)]);
    let whole = pieces.iter().find(|p| p.scope == Scope::File).unwrap();
    assert_eq!(whole.text, TEXT.trim_end());
    assert_eq!(whole.changed_lines, [3]);
}

#[test]
fn adjacent_changed_lines_make_one_diff_piece() {
    let pieces = cut_with(Vec::new(), &[file("app/shop.py", vec![4, 5, 6, 9])]);
    assert_eq!(
        spans(&pieces, Scope::Diff),
        [span("shop.py", 4, 6), span("shop.py", 9, 9)]
    );
    let first = pieces.iter().find(|p| p.scope == Scope::Diff).unwrap();
    assert_eq!(first.changed_lines, [4, 5, 6]);
    assert_eq!(first.text, "l4\nl5\nl6");
}

#[test]
fn a_diff_piece_takes_the_name_of_the_innermost_unit() {
    let pieces = cut_with(
        vec![class("Shop", 1, 9), method("total", 3, 5)],
        &[file("src/Shop.java", vec![4])],
    );
    assert_eq!(spans(&pieces, Scope::Diff), [span("total", 4, 4)]);
}

#[test]
fn a_whole_file_cuts_every_method_and_makes_no_diff_piece() {
    let whole = ChangedFile {
        whole_file: true,
        ..file("src/shop.rs", Vec::new())
    };
    let pieces = cut_with(
        vec![method("total", 1, 3), method("refund", 5, 7)],
        &[whole],
    );
    assert_eq!(
        spans(&pieces, Scope::Method),
        [span("total", 1, 3), span("refund", 5, 7)]
    );
    assert!(spans(&pieces, Scope::Diff).is_empty(), "{pieces:?}");
    assert_eq!(spans(&pieces, Scope::File), [span("shop.rs", 1, 10)]);
}

#[test]
fn pieces_come_by_first_line_then_scope() {
    let pieces = cut_with(
        vec![class("Shop", 1, 5), method("total", 2, 4)],
        &[file("src/Shop.java", vec![2])],
    );
    let order: Vec<(u32, Scope)> = pieces.iter().map(|p| (p.first_line, p.scope)).collect();
    assert_eq!(
        order,
        [
            (1, Scope::Class),
            (1, Scope::File),
            (2, Scope::Diff),
            (2, Scope::Method),
        ]
    );
}

#[test]
fn files_keep_their_order() {
    let pieces = cut_with(
        Vec::new(),
        &[file("b/two.go", vec![1]), file("a/one.go", vec![1])],
    );
    let paths: Vec<&str> = pieces
        .iter()
        .filter(|p| p.scope == Scope::File)
        .map(|p| p.path.as_str())
        .collect();
    assert_eq!(paths, ["b/two.go", "a/one.go"]);
}
