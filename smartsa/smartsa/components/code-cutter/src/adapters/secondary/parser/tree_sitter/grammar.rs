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
    /// The package the file declares, read from its root node; empty when none.
    pub package: fn(Node<'_>, &[u8]) -> String,
    /// The node kind of the root's package declaration (Java) or package
    /// clause (Go); `None` for a language whose package comes from the path.
    pub package_kind: Option<&'static str>,
    /// Where a method's header starts and where its body starts, if it has one.
    pub header: fn(Node<'_>) -> (Node<'_>, Option<Node<'_>>),
    /// The node kinds inside a header that the signature leaves out:
    /// annotations, attributes, decorators.
    pub skipped_kinds: &'static [&'static str],
    /// The receiver type of a method, `*` and type arguments stripped; empty
    /// when the method has none.
    pub receiver: fn(Node<'_>, &[u8]) -> String,
    /// The node that holds a class unit's direct members; `None` when it
    /// has none.
    pub members: fn(Node<'_>) -> Option<Node<'_>>,
}

/// The `body` child of a class node.
#[must_use]
pub fn field_body(node: Node<'_>) -> Option<Node<'_>> {
    node.child_by_field_name("body")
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

/// No package declaration, for a language whose package comes from the path.
#[must_use]
pub fn no_package(_root: Node<'_>, _source: &[u8]) -> String {
    String::new()
}

/// The node itself up to its `body` child.
#[must_use]
pub fn body_header(node: Node<'_>) -> (Node<'_>, Option<Node<'_>>) {
    (node, node.child_by_field_name("body"))
}

/// No receiver, for a language without receivers.
#[must_use]
pub fn no_receiver(_node: Node<'_>, _source: &[u8]) -> String {
    String::new()
}

/// The text of the first named child of a `kind` child of `root`, the child
/// of kind `skip` left out.
#[must_use]
pub fn declared_name(root: Node<'_>, kind: &str, skip: &[&str], source: &[u8]) -> String {
    let mut cursor = root.walk();
    let found = root
        .named_children(&mut cursor)
        .find(|child| child.kind() == kind);
    let Some(declaration) = found else {
        return String::new();
    };
    let mut cursor = declaration.walk();
    let name = declaration
        .named_children(&mut cursor)
        .find(|child| !skip.contains(&child.kind()));
    name.map(|child| text(child, source)).unwrap_or_default()
}

/// The header of a method: from the start of `start` to the start of `body`
/// (or the end of `start`), the nodes of `skipped` kinds left out, a trailing
/// `{` or `:` dropped, white space collapsed to one space, trimmed.
#[must_use]
pub fn signature(
    start: Node<'_>,
    body: Option<Node<'_>>,
    skipped: &[&str],
    source: &[u8],
) -> String {
    let from = start.start_byte();
    let to = body.map_or_else(|| start.end_byte(), |body| body.start_byte());
    let mut gaps = Vec::new();
    skipped_ranges(start, skipped, to, &mut gaps);
    let mut bytes = Vec::new();
    let mut at = from;
    for (gap_start, gap_end) in gaps {
        if gap_start > at {
            bytes.extend_from_slice(&source[at..gap_start.min(to)]);
        }
        at = at.max(gap_end);
    }
    if at < to {
        bytes.extend_from_slice(&source[at..to]);
    }
    let header = String::from_utf8_lossy(&bytes);
    let collapsed = header.split_whitespace().collect::<Vec<_>>().join(" ");
    let trimmed = collapsed.trim_end_matches(['{', ':']);
    trimmed.trim().to_owned()
}

/// The byte ranges, in order, of the descendants of `node` of a `skipped`
/// kind that start before `to`.
fn skipped_ranges(node: Node<'_>, skipped: &[&str], to: usize, gaps: &mut Vec<(usize, usize)>) {
    let mut cursor = node.walk();
    for child in node.named_children(&mut cursor) {
        if child.start_byte() >= to {
            break;
        }
        if skipped.contains(&child.kind()) {
            gaps.push((child.start_byte(), child.end_byte()));
        } else {
            skipped_ranges(child, skipped, to, gaps);
        }
    }
}

#[cfg(test)]
#[path = "grammar_test.rs"]
mod grammar_test;
