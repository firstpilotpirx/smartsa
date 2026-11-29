use tree_sitter::Node;

use super::grammar::{Grammar, body_header, declared_name, field_text, itself, named_unit};
use crate::core::domain::code_unit::UnitKind;

/// The name of the file's package clause.
fn package(root: Node<'_>, source: &[u8]) -> String {
    declared_name(root, "package_clause", &[], source)
}

/// The type of a method's receiver, `*` and type arguments stripped.
fn receiver(node: Node<'_>, source: &[u8]) -> String {
    let Some(list) = node.child_by_field_name("receiver") else {
        return String::new();
    };
    let mut cursor = list.walk();
    let parameter = list
        .named_children(&mut cursor)
        .find(|child| child.kind() == "parameter_declaration");
    let Some(kind) = parameter.and_then(|p| field_text(p, "type", source)) else {
        return String::new();
    };
    let bare = kind.trim_start_matches(['*', ' ']);
    bare.split('[').next().unwrap_or(bare).trim().to_owned()
}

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
        package,
        header: body_header,
        skipped_kinds: &[],
        receiver,
    }
}

#[cfg(test)]
#[path = "go_test.rs"]
mod go_test;
