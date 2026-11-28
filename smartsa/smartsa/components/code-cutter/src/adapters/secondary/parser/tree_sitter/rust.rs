use tree_sitter::Node;

use super::grammar::{Grammar, field_text, itself, named_unit};
use crate::core::domain::code_unit::UnitKind;

const CLASSES: [&str; 4] = ["struct_item", "enum_item", "union_item", "trait_item"];

/// An impl block is named after its type.
fn unit(node: Node<'_>, source: &[u8]) -> Option<(UnitKind, String)> {
    if node.kind() == "impl_item" {
        return field_text(node, "type", source).map(|name| (UnitKind::Class, name));
    }
    named_unit(node, source, &["function_item"], &CLASSES)
}

/// Rust: doc comments, comments and attributes above an item.
#[must_use]
pub fn grammar() -> Grammar {
    Grammar {
        language: tree_sitter_rust::LANGUAGE.into(),
        prefix_kinds: &["line_comment", "block_comment", "attribute_item"],
        unit,
        anchor: itself,
    }
}

#[cfg(test)]
#[path = "rust_test.rs"]
mod rust_test;
