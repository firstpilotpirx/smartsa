use super::{called_names, is_test};
use crate::core::domain::language::Language;

#[test]
fn called_names_are_identifiers_before_a_parenthesis() {
    let text = "func TestTotal(t *testing.T) {\n\tinv.Total ()\n\tx := sub(a)(b)\n\tok := 1\n}\n";
    assert_eq!(called_names(text), ["TestTotal", "Total", "sub"]);
}

#[test]
fn a_name_inside_a_longer_name_is_no_call() {
    assert_eq!(called_names("my_parse(1)"), ["my_parse"]);
}

#[test]
fn each_language_marks_its_tests() {
    let cases = [
        (Language::Java, "total", "@Test\nvoid total() {}", true),
        (
            Language::Java,
            "total",
            "@ParameterizedTest\nvoid total() {}",
            true,
        ),
        (
            Language::Java,
            "total",
            "@TestFactory\nvoid total() {}",
            false,
        ),
        (Language::Java, "total", "void total() {}", false),
        (Language::Go, "TestTotal", "func TestTotal() {}", true),
        (Language::Go, "Total", "func Total() {}", false),
        (Language::Python, "test_total", "def test_total():", true),
        (Language::Python, "total", "def total():", false),
        (Language::Rust, "total", "#[test]\nfn total() {}", true),
        (
            Language::Rust,
            "total",
            "#[tokio::test]\nasync fn total() {}",
            true,
        ),
        (Language::Rust, "total", "fn total() {}", false),
        (
            Language::TypeScript,
            "adds tax",
            "it('adds tax', () => {",
            true,
        ),
        (Language::TypeScript, "total", "function total() {", false),
    ];
    for (language, name, text, expected) in cases {
        assert_eq!(is_test(language, name, text), expected, "{text}");
    }
}
