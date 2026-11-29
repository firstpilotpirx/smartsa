use tree_sitter::Node;

use super::grammar::{
    Grammar, body_header, field_body, named_unit, no_package, no_receiver, wrapped,
};
use crate::core::domain::code_unit::UnitKind;

fn unit(node: Node<'_>, source: &[u8]) -> Option<(UnitKind, String)> {
    named_unit(
        node,
        source,
        &["function_definition"],
        &["class_definition"],
    )
}

/// A decorated definition stands for its function or class.
fn anchor(node: Node<'_>) -> Node<'_> {
    wrapped(node, &["decorated_definition"])
}

/// Python: decorators wrap the definition; comments stand above it.
#[must_use]
pub fn grammar() -> Grammar {
    Grammar {
        language: tree_sitter_python::LANGUAGE.into(),
        prefix_kinds: &["comment"],
        unit,
        anchor,
        package: no_package,
        package_kind: None,
        header: body_header,
        skipped_kinds: &["decorator"],
        receiver: no_receiver,
        members: field_body,
    }
}

#[cfg(test)]
#[path = "python_test.rs"]
mod python_test;
