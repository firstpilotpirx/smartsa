use super::grammar;
use crate::adapters::secondary::parser::tree_sitter::tree_sitter_parser::TreeSitterParser;
use crate::core::application::unit_parser::UnitParser;
use crate::core::domain::code_unit::UnitKind;
use crate::core::domain::language::Language;

#[test]
fn a_record_and_its_compact_constructor_are_units() {
    let text = "record P(int x) {\n  P {\n  }\n}\n";
    let units = TreeSitterParser::new().units(Language::Java, text);
    let found: Vec<_> = units.iter().map(|u| (u.kind, u.name.as_str())).collect();
    assert_eq!(found, [(UnitKind::Class, "P"), (UnitKind::Method, "P")]);
}

#[test]
fn the_package_is_the_package_declaration() {
    let parser = TreeSitterParser::new();
    let text = "package com.acme.billing;\n\nclass Order {}\n";
    assert_eq!(parser.package(Language::Java, text), "com.acme.billing");
    assert_eq!(parser.package(Language::Java, "class Order {}\n"), "");
}

#[test]
fn a_method_signature_leaves_out_annotations_and_body() {
    let text = "class Order {\n  @Override\n  public int total(int a,\n      int b) {\n    return a;\n  }\n}\n";
    let units = TreeSitterParser::new().units(Language::Java, text);
    let total = units.iter().find(|u| u.name == "total").unwrap();
    assert_eq!(total.signature, "public int total(int a, int b)");
    assert_eq!(total.receiver, "");
}

#[test]
fn comments_are_the_prefix_kinds() {
    assert_eq!(grammar().prefix_kinds, ["line_comment", "block_comment"]);
}
