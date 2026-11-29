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
        fn package(&self, language: Language, text: &str) -> String;
        fn package_line(&self, language: Language, text: &str) -> Option<u32>;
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
        signature: String::new(),
        receiver: String::new(),
        header_line: if kind == UnitKind::Class { start } else { 0 },
        member_lines: Vec::new(),
    }
}

fn method(name: &str, start: u32, end: u32) -> CodeUnit {
    unit(UnitKind::Method, name, start, end)
}

fn signed(name: &str, start: u32, end: u32, signature: &str) -> CodeUnit {
    CodeUnit {
        signature: signature.into(),
        ..method(name, start, end)
    }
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
        before_text: None,
        message: None,
    }
}

fn cut_with(units: Vec<CodeUnit>, files: &[ChangedFile]) -> Vec<Piece> {
    cut_in_package(units, "", files)
}

/// Cuts with a parser that reads `package` from the file's text.
fn cut_in_package(units: Vec<CodeUnit>, package: &str, files: &[ChangedFile]) -> Vec<Piece> {
    let mut parser = MockParser::new();
    parser.expect_units().returning(move |_, _| units.clone());
    let package = package.to_owned();
    parser
        .expect_package()
        .returning(move |_, _| package.clone());
    parser.expect_package_line().returning(|_, _| None);
    CutPieces::new(Box::new(parser)).cut(files)
}

fn only(pieces: &[Piece], scope: Scope) -> &Piece {
    let found: Vec<&Piece> = pieces.iter().filter(|p| p.scope == scope).collect();
    assert_eq!(found.len(), 1, "{pieces:?}");
    found[0]
}

/// `(package, class, function, signature, place)` of a piece.
fn facts(piece: &Piece) -> (&str, &str, &str, &str, &str) {
    (
        &piece.package,
        &piece.class,
        &piece.function,
        &piece.signature,
        &piece.place,
    )
}

#[test]
fn a_nested_class_gives_the_full_chain() {
    let pieces = cut_in_package(
        vec![
            class("Outer", 1, 9),
            class("Inner", 2, 8),
            signed("total", 3, 5, "int total()"),
        ],
        "com.acme",
        &[file("src/Outer.java", vec![4])],
    );
    assert_eq!(
        facts(only(&pieces, Scope::Method)),
        (
            "com.acme",
            "Outer.Inner",
            "total",
            "int total()",
            "com.acme.Outer.Inner.total"
        )
    );
}

#[test]
fn a_go_methods_class_is_its_receiver() {
    let total = CodeUnit {
        receiver: "Order".into(),
        ..signed("Total", 3, 5, "func (o *Order) Total() int")
    };
    let pieces = cut_in_package(vec![total], "billing", &[file("billing/order.go", vec![4])]);
    assert_eq!(
        facts(only(&pieces, Scope::Method)),
        (
            "billing",
            "Order",
            "Total",
            "func (o *Order) Total() int",
            "billing.Order.Total"
        )
    );
}

#[test]
fn a_rust_place_joins_with_two_colons_and_takes_the_path_package() {
    let pieces = cut_in_package(
        vec![
            class("Order", 1, 9),
            signed("total", 3, 5, "fn total(&self) -> u32"),
        ],
        "ignored",
        &[file("src/billing/order.rs", vec![4])],
    );
    let piece = only(&pieces, Scope::Method);
    assert_eq!(piece.package, "billing::order");
    assert_eq!(piece.place, "billing::order::Order::total");
}

#[test]
fn a_typescript_place_leaves_out_the_package() {
    let pieces = cut_with(
        vec![class("Order", 1, 9), method("total", 3, 5)],
        &[file("src/billing/order.ts", vec![4])],
    );
    let piece = only(&pieces, Scope::Method);
    assert_eq!(piece.package, "src/billing/order");
    assert_eq!(piece.place, "Order.total");
}

/// The pieces of `src/Order.java` in `com.acme`, line 4 changed inside the
/// method `int total()` of the class `Order`.
fn cut_signed_order() -> Vec<Piece> {
    cut_in_package(
        vec![class("Order", 1, 9), signed("total", 3, 5, "int total()")],
        "com.acme",
        &[file("src/Order.java", vec![4])],
    )
}

#[test]
fn a_diff_piece_takes_its_methods_facts() {
    let pieces = cut_signed_order();
    assert_eq!(
        facts(only(&pieces, Scope::Diff)),
        (
            "com.acme",
            "Order",
            "total",
            "int total()",
            "com.acme.Order.total"
        )
    );
}

#[test]
fn a_diff_piece_in_a_class_takes_its_chain() {
    let pieces = cut_in_package(
        vec![class("Order", 1, 9), method("total", 3, 5)],
        "com.acme",
        &[file("src/Order.java", vec![7])],
    );
    assert_eq!(
        facts(only(&pieces, Scope::Diff)),
        ("com.acme", "Order", "", "", "com.acme.Order")
    );
}

#[test]
fn a_diff_piece_outside_any_unit_has_only_the_package() {
    let pieces = cut_in_package(Vec::new(), "com.acme", &[file("src/Order.java", vec![4])]);
    assert_eq!(
        facts(only(&pieces, Scope::Diff)),
        ("com.acme", "", "", "", "com.acme")
    );
}

#[test]
fn a_file_piece_has_no_class_or_function() {
    let pieces = cut_signed_order();
    let whole = only(&pieces, Scope::File);
    assert_eq!(whole.path, "src/Order.java");
    assert_eq!(facts(whole), ("com.acme", "", "", "", "com.acme"));
}

#[test]
fn a_class_piece_chain_ends_with_itself() {
    let pieces = cut_in_package(
        vec![class("Order", 1, 9), method("total", 3, 5)],
        "com.acme",
        &[file("src/Order.java", vec![4])],
    );
    assert_eq!(
        facts(only(&pieces, Scope::Class)),
        ("com.acme", "Order", "", "", "com.acme.Order")
    );
}

#[test]
fn a_piece_with_no_facts_has_no_place() {
    let pieces = cut_with(Vec::new(), &[file("src/Order.java", vec![4])]);
    assert_eq!(only(&pieces, Scope::File).place, "");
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
    parser.expect_package().returning(|_, _| String::new());
    parser.expect_package_line().returning(|_, _| None);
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

/// The first line and scope of each piece, in order.
fn order(pieces: &[Piece]) -> Vec<(u32, Scope)> {
    pieces.iter().map(|p| (p.first_line, p.scope)).collect()
}

/// A class `Shop` of lines 1..=5 with a method `total` of lines 2..=4.
fn shop() -> Vec<CodeUnit> {
    vec![class("Shop", 1, 5), method("total", 2, 4)]
}

#[test]
fn pieces_come_by_first_line_then_scope() {
    let pieces = cut_with(shop(), &[file("src/Shop.java", vec![2])]);
    assert_eq!(
        order(&pieces),
        [
            (1, Scope::Class),
            (1, Scope::File),
            (2, Scope::Diff),
            (2, Scope::Method),
        ]
    );
}

const BEFORE: &str = "b1\nb2\nb3\nb4\nb5\nb6\nb7\nb8\nb9\n";

/// A file with the old text `BEFORE` and the message `message`.
fn changed_since(path: &str, changed_lines: Vec<u32>, message: Option<&str>) -> ChangedFile {
    ChangedFile {
        before_text: Some(BEFORE.into()),
        message: message.map(str::to_owned),
        ..file(path, changed_lines)
    }
}

/// Cuts with a parser that gives `before` for the text `BEFORE` and `after`
/// for any other text.
fn cut_changed(after: Vec<CodeUnit>, before: Vec<CodeUnit>, files: &[ChangedFile]) -> Vec<Piece> {
    cut_moved(after, before, None, files)
}

/// As `cut_changed`, with a parser that gives `package_line` as the package
/// line of the text after the change.
fn cut_moved(
    after: Vec<CodeUnit>,
    before: Vec<CodeUnit>,
    package_line: Option<u32>,
    files: &[ChangedFile],
) -> Vec<Piece> {
    let mut parser = MockParser::new();
    parser.expect_package_line().returning(
        move |_, text| {
            if text == BEFORE { None } else { package_line }
        },
    );
    parser.expect_units().returning(move |_, text| {
        if text == BEFORE {
            before.clone()
        } else {
            after.clone()
        }
    });
    parser.expect_package().returning(|_, _| String::new());
    CutPieces::new(Box::new(parser)).cut(files)
}

fn changes(pieces: &[Piece]) -> Vec<&Piece> {
    pieces.iter().filter(|p| p.scope == Scope::Change).collect()
}

#[test]
fn a_changed_method_with_an_old_version_is_a_change_piece() {
    let pieces = cut_changed(
        vec![signed("total", 2, 4, "int total()")],
        vec![signed("total", 1, 3, "int total()")],
        &[changed_since("src/Shop.java", vec![3], Some("Fix total"))],
    );
    let method = only(&pieces, Scope::Method);
    let change = only(&pieces, Scope::Change);
    assert_eq!(
        (change.name.as_str(), change.first_line, change.last_line),
        ("total", 2, 4)
    );
    assert_eq!(change.text, method.text);
    assert_eq!(change.changed_lines, [3]);
    assert_eq!(facts(change), facts(method));
    let before = change.before.as_ref().expect("the code before");
    assert_eq!((before.text.as_str(), before.first_line), ("b1\nb2\nb3", 1));
    assert_eq!(change.message.as_deref(), Some("Fix total"));
    assert_eq!(method.before, None);
}

#[test]
fn methods_of_one_name_are_matched_in_file_order() {
    let pieces = cut_changed(
        vec![method("save", 1, 3), method("save", 5, 7)],
        vec![method("save", 2, 4), method("save", 6, 8)],
        &[changed_since("src/Repo.java", vec![6], None)],
    );
    let found = changes(&pieces);
    assert_eq!(found.len(), 1, "{pieces:?}");
    assert_eq!(found[0].first_line, 5);
    let before = found[0].before.as_ref().expect("the code before");
    assert_eq!((before.text.as_str(), before.first_line), ("b6\nb7\nb8", 6));
}

#[test]
fn an_added_overload_has_no_change_piece() {
    let pieces = cut_changed(
        vec![method("save", 1, 3), method("save", 5, 7)],
        vec![method("save", 1, 3)],
        &[changed_since("src/Repo.java", vec![6], None)],
    );
    assert!(changes(&pieces).is_empty(), "{pieces:?}");
}

#[test]
fn a_new_method_has_no_change_piece() {
    let pieces = cut_changed(
        vec![method("total", 1, 3), method("refund", 5, 7)],
        vec![method("total", 1, 3)],
        &[changed_since("cmd/shop.go", vec![6], None)],
    );
    assert!(changes(&pieces).is_empty(), "{pieces:?}");
}

#[test]
fn a_nested_old_method_is_not_matched() {
    let pieces = cut_changed(
        vec![method("inner", 1, 3)],
        vec![method("outer", 1, 5), method("inner", 2, 3)],
        &[changed_since("app/shop.py", vec![2], None)],
    );
    assert!(changes(&pieces).is_empty(), "{pieces:?}");
}

#[test]
fn a_file_with_no_old_text_has_no_change_piece() {
    let pieces = cut_changed(
        vec![method("total", 1, 3)],
        vec![method("total", 1, 3)],
        &[file("src/shop.rs", vec![2])],
    );
    assert!(changes(&pieces).is_empty(), "{pieces:?}");
}

#[test]
fn a_whole_file_has_no_change_piece() {
    let whole = ChangedFile {
        whole_file: true,
        ..changed_since("src/shop.rs", Vec::new(), None)
    };
    let pieces = cut_changed(
        vec![method("total", 1, 3)],
        vec![method("total", 1, 3)],
        &[whole],
    );
    assert!(changes(&pieces).is_empty(), "{pieces:?}");
}

#[test]
fn a_change_piece_comes_right_after_its_method_piece() {
    let pieces = cut_changed(
        shop(),
        vec![method("total", 2, 4)],
        &[changed_since("src/Shop.java", vec![2], None)],
    );
    assert_eq!(
        order(&pieces),
        [
            (1, Scope::Class),
            (1, Scope::File),
            (2, Scope::Diff),
            (2, Scope::Method),
            (2, Scope::Change),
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

fn class_changes(pieces: &[Piece]) -> Vec<&Piece> {
    pieces
        .iter()
        .filter(|p| p.scope == Scope::ClassChange)
        .collect()
}

#[test]
fn a_changed_class_with_an_old_version_is_a_class_change_piece() {
    let pieces = cut_changed(
        vec![class("Order", 1, 9), signed("total", 3, 5, "int total()")],
        vec![class("Order", 2, 8), signed("total", 3, 5, "int total()")],
        &[changed_since("src/Order.java", vec![4], Some("Fix total"))],
    );
    let class_piece = only(&pieces, Scope::Class);
    let change = only(&pieces, Scope::ClassChange);
    assert_eq!(
        (change.name.as_str(), change.first_line, change.last_line),
        ("Order", 1, 9)
    );
    assert_eq!(change.text, class_piece.text);
    assert_eq!(change.changed_lines, [4]);
    assert_eq!(facts(change), facts(class_piece));
    let before = change.before.as_ref().expect("the class code before");
    assert_eq!(
        (before.text.as_str(), before.first_line),
        ("b2\nb3\nb4\nb5\nb6\nb7\nb8", 2)
    );
    assert_eq!(change.message.as_deref(), Some("Fix total"));
    assert_eq!(class_piece.before, None);
    assert_eq!(only(&pieces, Scope::Change).name, "total");
}

#[test]
fn classes_of_one_name_are_matched_in_file_order() {
    let pieces = cut_changed(
        vec![class("Node", 1, 3), class("Node", 5, 7)],
        vec![class("Node", 1, 3), class("Node", 6, 8)],
        &[changed_since("app/tree.py", vec![6], None)],
    );
    let found = class_changes(&pieces);
    assert_eq!(found.len(), 1, "{pieces:?}");
    assert_eq!(found[0].first_line, 5);
    let before = found[0].before.as_ref().expect("the class code before");
    assert_eq!(before.first_line, 6);
}

#[test]
fn a_new_class_has_no_class_change_piece() {
    let pieces = cut_changed(
        vec![class("Order", 1, 9)],
        vec![class("Invoice", 1, 9)],
        &[changed_since("src/Order.java", vec![4], None)],
    );
    assert!(class_changes(&pieces).is_empty(), "{pieces:?}");
}

#[test]
fn a_file_with_no_old_text_has_no_class_change_piece() {
    let pieces = cut_changed(
        vec![class("Order", 1, 9)],
        vec![class("Order", 1, 9)],
        &[file("src/Order.java", vec![4])],
    );
    assert!(class_changes(&pieces).is_empty(), "{pieces:?}");
}

#[test]
fn a_whole_file_has_no_class_change_piece() {
    let whole = ChangedFile {
        whole_file: true,
        ..changed_since("src/Order.java", Vec::new(), None)
    };
    let pieces = cut_changed(
        vec![class("Order", 1, 9)],
        vec![class("Order", 1, 9)],
        &[whole],
    );
    assert!(class_changes(&pieces).is_empty(), "{pieces:?}");
}

#[test]
fn a_class_change_piece_comes_right_after_its_class_piece() {
    let pieces = cut_changed(
        shop(),
        vec![class("Shop", 1, 5)],
        &[changed_since("src/Shop.java", vec![2], None)],
    );
    assert_eq!(
        order(&pieces),
        [
            (1, Scope::Class),
            (1, Scope::ClassChange),
            (1, Scope::File),
            (2, Scope::Diff),
            (2, Scope::Method),
        ]
    );
}

/// A class `Order` of lines 1..=9, declared on line `header`, with members
/// starting on `members`.
fn outlined(header: u32, members: Vec<u32>, last: u32) -> CodeUnit {
    CodeUnit {
        header_line: header,
        member_lines: members,
        ..class("Order", 1, last)
    }
}

#[test]
fn a_class_piece_has_its_short_form() {
    let pieces = cut_with(
        vec![outlined(2, vec![4, 7], 9), method("total", 3, 5)],
        &[file("src/Order.java", vec![4])],
    );
    let short = only(&pieces, Scope::Class)
        .short
        .clone()
        .expect("a short form");
    assert_eq!(
        short.lines,
        [
            (2, "l2".to_owned()),
            (4, "l4".to_owned()),
            (7, "l7".to_owned())
        ]
    );
    assert_eq!(short.before, None);
    for scope in [Scope::Method, Scope::File, Scope::Diff] {
        assert_eq!(only(&pieces, scope).short, None, "{scope:?}");
    }
}

#[test]
fn a_class_change_piece_has_the_short_form_before_the_change() {
    let pieces = cut_changed(
        vec![outlined(2, vec![4, 7], 9)],
        vec![outlined(1, vec![3, 5], 8)],
        &[changed_since("src/Order.java", vec![4], None)],
    );
    let short = only(&pieces, Scope::ClassChange)
        .short
        .clone()
        .expect("a short form");
    assert_eq!(
        short.lines,
        [
            (2, "l2".to_owned()),
            (4, "l4".to_owned()),
            (7, "l7".to_owned())
        ]
    );
    assert_eq!(
        short.before,
        Some(vec![
            (1, "b1".to_owned()),
            (3, "b3".to_owned()),
            (5, "b5".to_owned())
        ])
    );
}

/// Two outermost classes, `Order` (lines 3..=5, holding the method `total`)
/// and `Other` (lines 7..=9).
fn two_classes() -> Vec<CodeUnit> {
    vec![
        class("Order", 3, 5),
        method("total", 4, 4),
        class("Other", 7, 9),
    ]
}

#[test]
fn a_changed_java_package_line_counts_every_class_as_changed() {
    let pieces = cut_moved(
        two_classes(),
        vec![class("Order", 2, 4), class("Other", 6, 8)],
        Some(1),
        &[changed_since("src/Order.java", vec![1], None)],
    );
    assert_eq!(
        spans(&pieces, Scope::Class),
        [span("Order", 3, 5), span("Other", 7, 9)]
    );
    assert_eq!(
        spans(&pieces, Scope::ClassChange),
        [span("Order", 3, 5), span("Other", 7, 9)]
    );
    assert!(spans(&pieces, Scope::Method).is_empty(), "{pieces:?}");
}

#[test]
fn a_changed_go_package_clause_counts_every_class_as_changed() {
    let pieces = cut_moved(
        two_classes(),
        Vec::new(),
        Some(1),
        &[file("billing/order.go", vec![1])],
    );
    assert_eq!(
        spans(&pieces, Scope::Class),
        [span("Order", 3, 5), span("Other", 7, 9)]
    );
}

#[test]
fn a_changed_line_off_the_package_line_leaves_the_classes_unchanged() {
    let pieces = cut_moved(
        two_classes(),
        Vec::new(),
        Some(1),
        &[file("src/Order.java", vec![6])],
    );
    assert!(spans(&pieces, Scope::Class).is_empty(), "{pieces:?}");
}
