use tree_sitter::{Language as TsLanguage, Node};

use super::grammar::{
    Grammar, body_header, field_text, named_unit, no_package, no_receiver, wrapped,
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

/// A variable whose value is a function is a method unit named after it.
fn unit(node: Node<'_>, source: &[u8]) -> Option<(UnitKind, String)> {
    if node.kind() != "variable_declarator" {
        return named_unit(node, source, &METHODS, &CLASSES);
    }
    let value = node.child_by_field_name("value")?;
    if !FUNCTION_VALUES.contains(&value.kind()) {
        return None;
    }
    field_text(node, "name", source).map(|name| (UnitKind::Method, name))
}

/// A declarator stands as its declaration; an export as what it exports.
fn anchor(node: Node<'_>) -> Node<'_> {
    let node = if node.kind() == "variable_declarator" {
        wrapped(node, &DECLARATIONS)
    } else {
        node
    };
    wrapped(node, &["export_statement"])
}

/// A variable holding a function: its declaration up to the function's body.
fn header(node: Node<'_>) -> (Node<'_>, Option<Node<'_>>) {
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
        header,
        skipped_kinds: &["decorator"],
        receiver: no_receiver,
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
