use tree_sitter::{Node, Parser, Tree};

use super::grammar::{Grammar, signature};
use super::{go, java, python, rust, typescript};
use crate::core::application::unit_parser::UnitParser;
use crate::core::domain::code_unit::{CodeUnit, UnitKind};
use crate::core::domain::language::Language;

/// Finds method and class units with the tree-sitter grammar of each language.
#[derive(Debug, Default)]
pub struct TreeSitterParser;

impl TreeSitterParser {
    #[must_use]
    pub fn new() -> Self {
        Self
    }
}

/// The grammar of a code language; `None` for a config language.
fn grammar(language: Language) -> Option<Grammar> {
    match language {
        Language::Java => Some(java::grammar()),
        Language::Go => Some(go::grammar()),
        Language::Rust => Some(rust::grammar()),
        Language::Python => Some(python::grammar()),
        Language::TypeScript => Some(typescript::grammar()),
        Language::Tsx => Some(typescript::tsx_grammar()),
        Language::Toml
        | Language::Yaml
        | Language::Json
        | Language::Xml
        | Language::Gradle
        | Language::GoMod
        | Language::Dockerfile
        | Language::Sql => None,
    }
}

/// A 0-based row as a 1-based line.
fn line(row: usize) -> u32 {
    u32::try_from(row.saturating_add(1)).unwrap_or(u32::MAX)
}

/// The last row that holds text of `node`: a node that ends at column 0
/// (a line comment with its line break) ends on the row before.
fn last_row(node: Node<'_>) -> usize {
    let end = node.end_position();
    if end.column == 0 && end.row > node.start_position().row {
        end.row - 1
    } else {
        end.row
    }
}

/// Whether `above` ends on the row right before `below` starts, or on it.
fn touches(above: Node<'_>, below: Node<'_>) -> bool {
    below.start_position().row <= last_row(above) + 1
}

/// The first row of the unit: its anchor, moved up over every directly
/// preceding prefix node with no blank line between.
fn start_row(grammar: &Grammar, node: Node<'_>) -> usize {
    let mut top = (grammar.anchor)(node);
    while let Some(above) = top.prev_sibling() {
        if !grammar.prefix_kinds.contains(&above.kind()) || !touches(above, top) {
            break;
        }
        top = above;
    }
    top.start_position().row
}

fn unit_of(grammar: &Grammar, node: Node<'_>, source: &[u8]) -> Option<CodeUnit> {
    let (kind, name) = (grammar.unit)(node, source)?;
    let (signature, receiver) = if kind == UnitKind::Method {
        let (start, body) = (grammar.header)(node);
        (
            signature(start, body, grammar.skipped_kinds, source),
            (grammar.receiver)(node, source),
        )
    } else {
        (String::new(), String::new())
    };
    Some(CodeUnit {
        kind,
        node_kind: node.kind().to_owned(),
        name,
        start_line: line(start_row(grammar, node)),
        end_line: line(last_row(node)),
        start_byte: node.start_byte(),
        end_byte: node.end_byte(),
        signature,
        receiver,
        header_line: if kind == UnitKind::Class {
            line(name_node(node).unwrap_or(node).start_position().row)
        } else {
            0
        },
        member_lines: if kind == UnitKind::Class {
            member_lines(grammar, node, source)
        } else {
            Vec::new()
        },
    })
}

/// The node of a class's name: its `name` field, an impl block's `type`, a
/// Go type declaration's first spec name.
fn name_node(node: Node<'_>) -> Option<Node<'_>> {
    if let Some(name) = node
        .child_by_field_name("name")
        .or_else(|| node.child_by_field_name("type"))
    {
        return Some(name);
    }
    let mut cursor = node.walk();
    let spec = node
        .named_children(&mut cursor)
        .find(|child| matches!(child.kind(), "type_spec" | "type_alias"));
    spec.and_then(|spec| spec.child_by_field_name("name"))
}

/// The first line of each direct member of a class node: comments,
/// annotations, attributes, decorators and docstrings are no members, and a
/// member's own annotations are skipped.
fn member_lines(grammar: &Grammar, node: Node<'_>, source: &[u8]) -> Vec<u32> {
    let Some(body) = (grammar.members)(node) else {
        return Vec::new();
    };
    let mut lines = Vec::new();
    collect_members(grammar, body, source, &mut lines);
    lines.sort_unstable();
    lines.dedup();
    lines
}

/// Groups of members that stand inside a body, such as a Java enum's
/// declarations after its constants.
const MEMBER_GROUPS: [&str; 1] = ["enum_body_declarations"];

fn collect_members(grammar: &Grammar, body: Node<'_>, source: &[u8], lines: &mut Vec<u32>) {
    let mut cursor = body.walk();
    for child in body.named_children(&mut cursor) {
        if MEMBER_GROUPS.contains(&child.kind()) {
            collect_members(grammar, child, source, lines);
            continue;
        }
        if grammar.prefix_kinds.contains(&child.kind())
            || grammar.skipped_kinds.contains(&child.kind())
            || is_docstring(child)
        {
            continue;
        }
        if let Some(row) = first_row(child, grammar.skipped_kinds) {
            lines.push(line(row));
        }
    }
}

/// A statement that holds only a string: a Python docstring.
fn is_docstring(node: Node<'_>) -> bool {
    if node.kind() != "expression_statement" || node.named_child_count() != 1 {
        return false;
    }
    node.named_child(0)
        .is_some_and(|child| child.kind() == "string")
}

/// The row of the first token of `node` outside the nodes of `skipped` kinds.
fn first_row(node: Node<'_>, skipped: &[&str]) -> Option<usize> {
    if node.child_count() == 0 {
        return Some(node.start_position().row);
    }
    let mut cursor = node.walk();
    let children: Vec<Node<'_>> = node.children(&mut cursor).collect();
    children
        .into_iter()
        .filter(|child| !skipped.contains(&child.kind()))
        .find_map(|child| first_row(child, skipped))
}

fn parse(grammar: &Grammar, text: &str) -> Option<Tree> {
    let mut parser = Parser::new();
    parser.set_language(&grammar.language).ok()?;
    parser.parse(text, None)
}

impl UnitParser for TreeSitterParser {
    fn package(&self, language: Language, text: &str) -> String {
        let Some(grammar) = grammar(language) else {
            return String::new();
        };
        parse(&grammar, text).map_or_else(String::new, |tree| {
            (grammar.package)(tree.root_node(), text.as_bytes())
        })
    }

    fn package_line(&self, language: Language, text: &str) -> Option<u32> {
        let grammar = grammar(language)?;
        let kind = grammar.package_kind?;
        let tree = parse(&grammar, text)?;
        let root = tree.root_node();
        let mut cursor = root.walk();
        let found = root
            .named_children(&mut cursor)
            .find(|child| child.kind() == kind)
            .map(|child| line(child.start_position().row));
        found
    }

    fn units(&self, language: Language, text: &str) -> Vec<CodeUnit> {
        let Some(grammar) = grammar(language) else {
            return Vec::new();
        };
        let Some(tree) = parse(&grammar, text) else {
            return Vec::new();
        };
        let source = text.as_bytes();
        let mut units = Vec::new();
        let mut stack = vec![tree.root_node()];
        while let Some(node) = stack.pop() {
            units.extend(unit_of(&grammar, node, source));
            let first = stack.len();
            let mut cursor = node.walk();
            stack.extend(node.named_children(&mut cursor));
            stack[first..].reverse();
        }
        units
    }
}

#[cfg(test)]
#[path = "tree_sitter_parser_test.rs"]
mod tree_sitter_parser_test;
