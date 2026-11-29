use tree_sitter::Node;

use super::grammar::{
    Grammar, body_header, declared_name, field_body, itself, named_unit, no_receiver,
};
use crate::core::domain::code_unit::UnitKind;

/// The name of the file's package declaration.
fn package(root: Node<'_>, source: &[u8]) -> String {
    declared_name(
        root,
        "package_declaration",
        &["marker_annotation", "annotation"],
        source,
    )
}

const METHODS: [&str; 3] = [
    "method_declaration",
    "constructor_declaration",
    "compact_constructor_declaration",
];
const CLASSES: [&str; 5] = [
    "class_declaration",
    "interface_declaration",
    "enum_declaration",
    "record_declaration",
    "annotation_type_declaration",
];

fn unit(node: Node<'_>, source: &[u8]) -> Option<(UnitKind, String)> {
    named_unit(node, source, &METHODS, &CLASSES)
}

/// Java: annotations sit in the node's modifiers, comments above it.
#[must_use]
pub fn grammar() -> Grammar {
    Grammar {
        language: tree_sitter_java::LANGUAGE.into(),
        prefix_kinds: &["line_comment", "block_comment"],
        unit,
        anchor: itself,
        package,
        package_kind: Some("package_declaration"),
        header: body_header,
        skipped_kinds: &["marker_annotation", "annotation"],
        receiver: no_receiver,
        members: field_body,
    }
}

#[cfg(test)]
#[path = "java_test.rs"]
mod java_test;
