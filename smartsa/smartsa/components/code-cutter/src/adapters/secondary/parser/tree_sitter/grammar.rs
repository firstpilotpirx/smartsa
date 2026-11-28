use tree_sitter::{Language as TsLanguage, Node};

use crate::core::domain::code_unit::UnitKind;

/// The unit kind and name of a node, `None` when the node is no unit.
pub type UnitOf = fn(Node<'_>, &[u8]) -> Option<(UnitKind, String)>;

/// What the parser needs to know of one language's grammar.
pub struct Grammar {
    pub language: TsLanguage,
    /// The node kinds that, directly above a unit, start the unit's piece:
    /// comments, annotations, attributes, decorators.
    pub prefix_kinds: &'static [&'static str],
    pub unit: UnitOf,
    /// The outermost node that stands for the unit (a wrapper such as an
    /// export statement or a decorated definition), else the node itself.
    pub anchor: fn(Node<'_>) -> Node<'_>,
}

/// The source text of `node`.
#[must_use]
pub fn text(node: Node<'_>, source: &[u8]) -> String {
    node.utf8_text(source).unwrap_or_default().to_owned()
}

/// The text of the `field` child of `node`.
#[must_use]
pub fn field_text(node: Node<'_>, field: &str, source: &[u8]) -> Option<String> {
    node.child_by_field_name(field)
        .map(|child| text(child, source))
}

/// The `name` field of `node` when its kind is in `methods` or `classes`.
#[must_use]
pub fn named_unit(
    node: Node<'_>,
    source: &[u8],
    methods: &[&str],
    classes: &[&str],
) -> Option<(UnitKind, String)> {
    let kind = if methods.contains(&node.kind()) {
        UnitKind::Method
    } else if classes.contains(&node.kind()) {
        UnitKind::Class
    } else {
        return None;
    };
    field_text(node, "name", source).map(|name| (kind, name))
}

/// The parent of `node` when its kind is in `wrappers`, else `node`.
#[must_use]
pub fn wrapped<'a>(node: Node<'a>, wrappers: &[&str]) -> Node<'a> {
    node.parent()
        .filter(|parent| wrappers.contains(&parent.kind()))
        .unwrap_or(node)
}

/// The node itself, for a grammar without wrappers.
#[must_use]
pub fn itself(node: Node<'_>) -> Node<'_> {
    node
}

#[cfg(test)]
#[path = "grammar_test.rs"]
mod grammar_test;
