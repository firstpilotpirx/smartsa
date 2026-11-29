use crate::adapters::secondary::parser::tree_sitter::tree_sitter_parser::TreeSitterParser;
use crate::core::application::unit_parser::UnitParser;
use crate::core::domain::language::Language;

#[test]
fn a_function_signature_leaves_out_decorator_colon_and_body() {
    let text = "@cached\ndef total(a: int) -> int:\n    return a\n";
    let units = TreeSitterParser::new().units(Language::Python, text);
    assert_eq!(units[0].signature, "def total(a: int) -> int");
}

#[test]
fn a_decorator_starts_the_function() {
    let text = "x = 1\n@cached\n@logged\ndef total(a):\n    return a\n";
    let units = TreeSitterParser::new().units(Language::Python, text);
    assert_eq!((units[0].start_line, units[0].end_line), (2, 5));
}
