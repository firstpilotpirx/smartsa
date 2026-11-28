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
fn comments_are_the_prefix_kinds() {
    assert_eq!(grammar().prefix_kinds, ["line_comment", "block_comment"]);
}
