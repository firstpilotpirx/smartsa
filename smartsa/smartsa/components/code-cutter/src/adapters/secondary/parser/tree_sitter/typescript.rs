use tree_sitter::{Language as TsLanguage, Node};

use super::grammar::{
    Grammar, body_header, field_body, field_text, named_unit, no_package, no_receiver, text,
    wrapped,
};
use crate::core::domain::code_unit::UnitKind;

const METHODS: [&str; 3] = [
    "function_declaration",
    "generator_function_declaration",
    "method_definition",
];
const CLASSES: [&str; 4] = [
    "class_declaration",
    "abstract_class_declaration",
    "interface_declaration",
    "enum_declaration",
];
const FUNCTION_VALUES: [&str; 2] = ["arrow_function", "function_expression"];
const DECLARATIONS: [&str; 2] = ["lexical_declaration", "variable_declaration"];
/// The functions whose call with a function as its last argument is a test.
const TEST_CALLS: [&str; 2] = ["it", "test"];
const STRING_KINDS: [&str; 2] = ["string", "template_string"];

/// A variable whose value is a function is a method unit named after it; a
/// test callback is a method unit named by its title.
fn unit(node: Node<'_>, source: &[u8]) -> Option<(UnitKind, String)> {
    if node.kind() == "call_expression" {
        return test_callback(node, source).map(|name| (UnitKind::Method, name));
    }
    if node.kind() != "variable_declarator" {
        return named_unit(node, source, &METHODS, &CLASSES);
    }
    let value = node.child_by_field_name("value")?;
    if !FUNCTION_VALUES.contains(&value.kind()) {
        return None;
    }
    field_text(node, "name", source).map(|name| (UnitKind::Method, name))
}

/// The last argument of a call when it is a function.
fn callback(call: Node<'_>) -> Option<Node<'_>> {
    let arguments = call.child_by_field_name("arguments")?;
    let mut cursor = arguments.walk();
    let last = arguments.named_children(&mut cursor).last()?;
    FUNCTION_VALUES.contains(&last.kind()).then_some(last)
}

/// The title of an `it(...)` or `test(...)` call whose last argument is a
/// function: its first argument's text without quotes.
fn test_callback(call: Node<'_>, source: &[u8]) -> Option<String> {
    let function = call.child_by_field_name("function")?;
    if function.kind() != "identifier" || !TEST_CALLS.contains(&text(function, source).as_str()) {
        return None;
    }
    callback(call)?;
    let title = call.child_by_field_name("arguments")?.named_child(0)?;
    if !STRING_KINDS.contains(&title.kind()) {
        return None;
    }
    let quoted = text(title, source);
    Some(quoted.trim_matches(['\'', '"', '`']).to_owned())
}

/// A declarator stands as its declaration; an export as what it exports; a
/// test callback as its statement.
fn anchor(node: Node<'_>) -> Node<'_> {
    let node = match node.kind() {
        "variable_declarator" => wrapped(node, &DECLARATIONS),
        "call_expression" => wrapped(node, &["expression_statement"]),
        _ => node,
    };
    wrapped(node, &["export_statement"])
}

/// A variable holding a function: its declaration up to the function's body;
/// a test callback: the call up to the callback's body.
fn header(node: Node<'_>) -> (Node<'_>, Option<Node<'_>>) {
    if node.kind() == "call_expression" {
        let body = callback(node).and_then(|function| function.child_by_field_name("body"));
        return (node, body);
    }
    if node.kind() != "variable_declarator" {
        return body_header(node);
    }
    let body = node
        .child_by_field_name("value")
        .and_then(|value| value.child_by_field_name("body"));
    (wrapped(node, &DECLARATIONS), body)
}

fn grammar_of(language: TsLanguage) -> Grammar {
    Grammar {
        language,
        prefix_kinds: &["comment", "decorator"],
        unit,
        anchor,
        package: no_package,
        package_kind: None,
        header,
        skipped_kinds: &["decorator"],
        receiver: no_receiver,
        members: field_body,
    }
}

/// TypeScript: comments and decorators above a unit or its export.
#[must_use]
pub fn grammar() -> Grammar {
    grammar_of(tree_sitter_typescript::LANGUAGE_TYPESCRIPT.into())
}

/// TypeScript with JSX: the same units as TypeScript.
#[must_use]
pub fn tsx_grammar() -> Grammar {
    grammar_of(tree_sitter_typescript::LANGUAGE_TSX.into())
}

#[cfg(test)]
#[path = "typescript_test.rs"]
mod typescript_test;
