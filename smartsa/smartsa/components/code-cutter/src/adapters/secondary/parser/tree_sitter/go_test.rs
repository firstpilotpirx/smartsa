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
fn the_package_is_the_package_clause() {
    let text = "package billing\n\nfunc Total() int { return 1 }\n";
    assert_eq!(
        TreeSitterParser::new().package(Language::Go, text),
        "billing"
    );
}

#[test]
fn a_method_has_its_receiver_type_and_signature() {
    let text = "package p\n\nfunc (o *Order) Total() int {\n\treturn 1\n}\n";
    let units = TreeSitterParser::new().units(Language::Go, text);
    assert_eq!(units[0].signature, "func (o *Order) Total() int");
    assert_eq!(units[0].receiver, "Order");
}

#[test]
fn a_receiver_loses_its_type_arguments() {
    let text = "package p\n\nfunc (s *Stack[T]) Push(v T) {\n}\n";
    let units = TreeSitterParser::new().units(Language::Go, text);
    assert_eq!(units[0].receiver, "Stack");
}

#[test]
fn a_function_has_no_receiver() {
    let text = "package p\n\nfunc Total(a int) int {\n\treturn a\n}\n";
    let units = TreeSitterParser::new().units(Language::Go, text);
    assert_eq!(units[0].signature, "func Total(a int) int");
    assert_eq!(units[0].receiver, "");
}

#[test]
fn a_function_literal_is_no_unit() {
    let text = "package p\n\nvar f = func() int { return 1 }\n";
    assert_eq!(
        TreeSitterParser::new().units(Language::Go, text),
        Vec::new()
    );
}
