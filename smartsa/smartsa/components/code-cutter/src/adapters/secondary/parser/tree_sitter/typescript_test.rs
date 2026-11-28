use crate::adapters::secondary::parser::tree_sitter::tree_sitter_parser::TreeSitterParser;
use crate::core::application::unit_parser::UnitParser;
use crate::core::domain::language::Language;

fn names(language: Language, text: &str) -> Vec<String> {
    TreeSitterParser::new()
        .units(language, text)
        .into_iter()
        .map(|u| u.name)
        .collect()
}

#[test]
fn a_variable_is_a_unit_only_when_its_value_is_a_function() {
    let text = "const a = 1;\nconst b = () => 1;\nlet c = function () {};\n";
    assert_eq!(names(Language::TypeScript, text), ["b", "c"]);
}

#[test]
fn tsx_finds_the_same_units() {
    assert_eq!(names(Language::Tsx, "const V = () => <p/>;\n"), ["V"]);
}
