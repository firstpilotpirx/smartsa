use crate::adapters::secondary::parser::tree_sitter::tree_sitter_parser::TreeSitterParser;
use crate::core::application::unit_parser::UnitParser;
use crate::core::domain::code_unit::UnitKind;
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

fn signature(text: &str, name: &str) -> String {
    TreeSitterParser::new()
        .units(Language::TypeScript, text)
        .into_iter()
        .find(|u| u.name == name)
        .map(|u| u.signature)
        .unwrap()
}

#[test]
fn a_method_signature_leaves_out_decorator_and_body() {
    let text = "class Order {\n  @log\n  total(a: number): number {\n    return a;\n  }\n}\n";
    assert_eq!(signature(text, "total"), "total(a: number): number");
}

#[test]
fn a_function_variable_signature_is_the_declaration_up_to_the_body() {
    let text = "export const sum = (a: number): number => {\n  return a;\n};\n";
    assert_eq!(signature(text, "sum"), "const sum = (a: number): number =>");
}

#[test]
fn test_callbacks_are_method_pieces() {
    let text = "describe('Invoice', () => {\n  it('adds tax', () => {\n    total();\n  });\n  test(\"rounds\", function () {\n    round();\n  });\n});\n";
    let methods: Vec<(String, u32, u32)> = TreeSitterParser::new()
        .units(Language::TypeScript, text)
        .into_iter()
        .filter(|u| u.kind == UnitKind::Method)
        .map(|u| (u.name, u.start_line, u.end_line))
        .collect();
    assert_eq!(
        methods,
        [("adds tax".to_owned(), 2, 4), ("rounds".to_owned(), 5, 7)]
    );
}

#[test]
fn a_describe_call_is_no_unit() {
    let text = "describe('Invoice', () => {\n  const a = 1;\n});\n";
    assert_eq!(names(Language::TypeScript, text), Vec::<String>::new());
}

#[test]
fn tsx_finds_the_same_units() {
    assert_eq!(names(Language::Tsx, "const V = () => <p/>;\n"), ["V"]);
}
