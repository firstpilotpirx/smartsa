use super::{TreeSitterParser, line};
use crate::core::application::unit_parser::UnitParser;
use crate::core::domain::language::Language;

#[test]
fn a_row_is_one_line_lower() {
    assert_eq!(line(0), 1);
    assert_eq!(line(41), 42);
}

#[test]
fn a_comment_with_its_line_break_still_touches_the_unit() {
    let text = "// one\n// two\nfn f() {}\n";
    let units = TreeSitterParser::new().units(Language::Rust, text);
    assert_eq!((units[0].start_line, units[0].end_line), (1, 3));
}

#[test]
fn a_blank_line_stops_the_comments() {
    let text = "// far\n\n// near\nfn f() {}\n";
    let units = TreeSitterParser::new().units(Language::Rust, text);
    assert_eq!(units[0].start_line, 3);
}

#[test]
fn a_config_language_has_no_units() {
    let text = "name: shop\njobs:\n  test:\n    runs-on: ubuntu\n";
    assert_eq!(
        TreeSitterParser::new().units(Language::Yaml, text),
        Vec::new()
    );
}

#[test]
fn an_empty_text_has_no_units() {
    assert_eq!(
        TreeSitterParser::new().units(Language::Java, ""),
        Vec::new()
    );
}
