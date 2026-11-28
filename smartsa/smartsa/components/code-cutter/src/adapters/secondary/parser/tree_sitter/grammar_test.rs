use tree_sitter::{Node, Parser};

use super::{field_text, itself, named_unit, text, wrapped};
use crate::core::domain::code_unit::UnitKind;

const SOURCE: &str = "@cached\ndef total(a):\n    return a\n";

fn with_function(check: impl Fn(Node<'_>)) {
    let mut parser = Parser::new();
    parser
        .set_language(&tree_sitter_python::LANGUAGE.into())
        .unwrap();
    let tree = parser.parse(SOURCE, None).unwrap();
    let decorated = tree.root_node().named_child(0).unwrap();
    let function = decorated.child_by_field_name("definition").unwrap();
    check(function);
}

#[test]
fn a_named_unit_of_a_listed_kind_gets_its_kind_and_name() {
    with_function(|node| {
        let source = SOURCE.as_bytes();
        assert_eq!(
            named_unit(node, source, &["function_definition"], &[]),
            Some((UnitKind::Method, "total".to_owned()))
        );
        assert_eq!(
            named_unit(node, source, &[], &["function_definition"]).map(|u| u.0),
            Some(UnitKind::Class)
        );
        assert_eq!(named_unit(node, source, &[], &[]), None);
        assert_eq!(field_text(node, "name", source).as_deref(), Some("total"));
        assert!(text(node, source).starts_with("def total"));
    });
}

#[test]
fn a_wrapper_parent_stands_for_the_node() {
    with_function(|node| {
        assert_eq!(
            wrapped(node, &["decorated_definition"]).kind(),
            "decorated_definition"
        );
        assert_eq!(wrapped(node, &["module"]).kind(), "function_definition");
        assert_eq!(itself(node).kind(), "function_definition");
    });
}
