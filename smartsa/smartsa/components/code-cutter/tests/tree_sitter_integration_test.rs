//! The tree-sitter parser adapter over one invented fixture per language: every
//! unit kind of the design's table, its name, its first line (comments,
//! annotations, attributes and decorators above it included) and last line.

use code_cutter::adapters::secondary::parser::tree_sitter::tree_sitter_parser::TreeSitterParser;
use code_cutter::core::application::unit_parser::UnitParser;
use code_cutter::core::domain::code_unit::UnitKind;
use code_cutter::core::domain::language::Language;

const JAVA: &str = include_str!("fixtures/units/java.txt");
const GO: &str = include_str!("fixtures/units/go.txt");
const RUST: &str = include_str!("fixtures/units/rust.txt");
const PYTHON: &str = include_str!("fixtures/units/python.txt");
const TYPESCRIPT: &str = include_str!("fixtures/units/typescript.txt");
const TSX: &str = include_str!("fixtures/units/tsx.txt");

/// `(kind, node kind, name, first line, last line)` of every unit, in order.
type Row = (UnitKind, &'static str, &'static str, u32, u32);

const M: UnitKind = UnitKind::Method;
const C: UnitKind = UnitKind::Class;

fn assert_units(language: Language, text: &str, expected: &[Row]) {
    let units = TreeSitterParser::new().units(language, text);
    let found: Vec<(UnitKind, String, String, u32, u32)> = units
        .iter()
        .map(|u| {
            (
                u.kind,
                u.node_kind.clone(),
                u.name.clone(),
                u.start_line,
                u.end_line,
            )
        })
        .collect();
    let wanted: Vec<(UnitKind, String, String, u32, u32)> = expected
        .iter()
        .map(|(kind, node, name, start, end)| {
            (*kind, (*node).to_owned(), (*name).to_owned(), *start, *end)
        })
        .collect();
    assert_eq!(found, wanted, "{language:?}");
}

#[test]
fn java_units() {
    assert_units(
        Language::Java,
        JAVA,
        &[
            (C, "class_declaration", "Shop", 3, 25),
            (M, "constructor_declaration", "Shop", 6, 8),
            (M, "method_declaration", "total", 10, 19),
            (C, "class_declaration", "Inner", 21, 24),
            (M, "method_declaration", "deep", 22, 23),
            (C, "interface_declaration", "Priced", 27, 29),
            (M, "method_declaration", "price", 28, 28),
            (C, "enum_declaration", "Color", 31, 33),
            (C, "record_declaration", "Point", 35, 38),
            (M, "compact_constructor_declaration", "Point", 36, 37),
            (C, "annotation_type_declaration", "Marker", 40, 41),
        ],
    );
}

#[test]
fn go_units() {
    assert_units(
        Language::Go,
        GO,
        &[
            (C, "type_declaration", "Shop", 3, 6),
            (M, "method_declaration", "Total", 8, 14),
            (M, "function_declaration", "Refund", 16, 18),
            (C, "type_declaration", "Priced", 20, 24),
        ],
    );
}

#[test]
fn rust_units() {
    assert_units(
        Language::Rust,
        RUST,
        &[
            (C, "struct_item", "Shop", 1, 5),
            (C, "impl_item", "Shop", 7, 16),
            (M, "function_item", "total", 8, 15),
            (M, "function_item", "helper", 11, 13),
            (C, "enum_item", "Color", 18, 20),
            (C, "union_item", "Bits", 22, 24),
            (C, "trait_item", "Priced", 26, 28),
        ],
    );
}

#[test]
fn python_units() {
    assert_units(
        Language::Python,
        PYTHON,
        &[
            (C, "class_definition", "Shop", 1, 11),
            (M, "function_definition", "total", 6, 11),
            (M, "function_definition", "helper", 9, 10),
            (M, "function_definition", "refund", 14, 15),
        ],
    );
}

#[test]
fn typescript_units() {
    assert_units(
        Language::TypeScript,
        TYPESCRIPT,
        &[
            (C, "class_declaration", "Shop", 1, 9),
            (M, "method_definition", "total", 3, 8),
            (M, "variable_declarator", "inner", 6, 6),
            (M, "generator_function_declaration", "ids", 11, 13),
            (M, "variable_declarator", "refund", 15, 17),
            (M, "variable_declarator", "twice", 19, 21),
            (C, "abstract_class_declaration", "Base", 23, 23),
            (C, "interface_declaration", "Priced", 25, 27),
            (C, "enum_declaration", "Color", 29, 31),
            (M, "function_declaration", "plain", 33, 33),
        ],
    );
}

#[test]
fn tsx_units() {
    assert_units(
        Language::Tsx,
        TSX,
        &[(M, "function_declaration", "View", 1, 3)],
    );
}

#[test]
fn a_text_with_a_syntax_error_still_gives_the_units_found() {
    let text = "fn total() -> u32 {\n    1\n}\n\nfn broken( {\n";
    let units = TreeSitterParser::new().units(Language::Rust, text);
    assert!(
        units
            .iter()
            .any(|u| u.name == "total" && u.start_line == 1 && u.end_line == 3),
        "{units:?}"
    );
}
