use tree_sitter::Node;

use super::grammar::{Grammar, field_text, itself, named_unit};
use crate::core::domain::code_unit::UnitKind;

const METHODS: [&str; 2] = ["function_declaration", "method_declaration"];

/// A type declaration is named after its first type spec.
fn unit(node: Node<'_>, source: &[u8]) -> Option<(UnitKind, String)> {
    if node.kind() != "type_declaration" {
        return named_unit(node, source, &METHODS, &[]);
    }
    let mut cursor = node.walk();
    let spec = node
        .named_children(&mut cursor)
        .find(|child| matches!(child.kind(), "type_spec" | "type_alias"))?;
    field_text(spec, "name", source).map(|name| (UnitKind::Class, name))
}

/// Go: comments above a declaration.
#[must_use]
pub fn grammar() -> Grammar {
    Grammar {
        language: tree_sitter_go::LANGUAGE.into(),
        prefix_kinds: &["comment"],
        unit,
        anchor: itself,
    }
}

#[cfg(test)]
#[path = "go_test.rs"]
mod go_test;
