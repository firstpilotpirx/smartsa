use tree_sitter::{Node, Parser};

use super::grammar::Grammar;
use super::{go, java, python, rust, typescript};
use crate::core::application::unit_parser::UnitParser;
use crate::core::domain::code_unit::CodeUnit;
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
    Some(CodeUnit {
        kind,
        node_kind: node.kind().to_owned(),
        name,
        start_line: line(start_row(grammar, node)),
        end_line: line(last_row(node)),
        start_byte: node.start_byte(),
        end_byte: node.end_byte(),
    })
}

impl UnitParser for TreeSitterParser {
    fn units(&self, language: Language, text: &str) -> Vec<CodeUnit> {
        let Some(grammar) = grammar(language) else {
            return Vec::new();
        };
        let mut parser = Parser::new();
        if parser.set_language(&grammar.language).is_err() {
            return Vec::new();
        }
        let Some(tree) = parser.parse(text, None) else {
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
