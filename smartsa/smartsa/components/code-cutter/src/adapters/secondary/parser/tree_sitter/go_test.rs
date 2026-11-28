use crate::adapters::secondary::parser::tree_sitter::tree_sitter_parser::TreeSitterParser;
use crate::core::application::unit_parser::UnitParser;
use crate::core::domain::code_unit::UnitKind;
use crate::core::domain::language::Language;

#[test]
fn a_type_declaration_is_named_after_its_first_spec() {
    let text = "package p\n\ntype (\n\tA int\n\tB int\n)\n";
    let units = TreeSitterParser::new().units(Language::Go, text);
    let found: Vec<_> = units.iter().map(|u| (u.kind, u.name.as_str())).collect();
    assert_eq!(found, [(UnitKind::Class, "A")]);
}

#[test]
fn a_function_literal_is_no_unit() {
    let text = "package p\n\nvar f = func() int { return 1 }\n";
    assert_eq!(
        TreeSitterParser::new().units(Language::Go, text),
        Vec::new()
    );
}
