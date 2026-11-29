/// Whether a unit is a function or method, or a type declaration.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum UnitKind {
    Method,
    Class,
}

/// A method or class unit the parser found in a file.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CodeUnit {
    pub kind: UnitKind,
    /// The grammar's node kind, such as `method_declaration`.
    pub node_kind: String,
    pub name: String,
    /// The first line, 1-based, of the doc comments, comments, annotations,
    /// attributes or decorators directly above the unit, else of the unit.
    pub start_line: u32,
    /// The last line, 1-based.
    pub end_line: u32,
    /// The byte range of the unit's node, without what stands above it.
    pub start_byte: usize,
    pub end_byte: usize,
    /// A method's header without body, annotations, attributes or
    /// decorators, white space collapsed; empty for a class.
    pub signature: String,
    /// A Go method's receiver type, `*` and type arguments stripped; empty
    /// otherwise.
    pub receiver: String,
    /// A class's declaration line: the line, 1-based, that holds its name
    /// (an impl block's type); 0 for a method.
    pub header_line: u32,
    /// The first line, 1-based, of each direct named member of a class's
    /// body, past the member's own doc comments, annotations, attributes and
    /// decorators (the line of its name when it has one), in order; comments
    /// and docstrings are no members. Empty for a method.
    pub member_lines: Vec<u32>,
}

impl CodeUnit {
    /// Whether this unit's node holds the other, a different node.
    #[must_use]
    pub fn holds(&self, other: &Self) -> bool {
        let same = self.start_byte == other.start_byte && self.end_byte == other.end_byte;
        !same && self.start_byte <= other.start_byte && other.end_byte <= self.end_byte
    }

    /// Whether `line` is within the unit's lines, both ends included.
    #[must_use]
    pub fn holds_line(&self, line: u32) -> bool {
        (self.start_line..=self.end_line).contains(&line)
    }

    /// The size of the unit's node, to find the innermost of several.
    #[must_use]
    pub fn size(&self) -> usize {
        self.end_byte.saturating_sub(self.start_byte)
    }
}

#[cfg(test)]
#[path = "code_unit_test.rs"]
mod code_unit_test;
