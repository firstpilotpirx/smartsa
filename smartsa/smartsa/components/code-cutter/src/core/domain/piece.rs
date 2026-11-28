use super::language::Language;
use super::scope::Scope;

/// A piece of changed code: what the rule selector and the model read.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Piece {
    /// Repository-relative, with `/`.
    pub path: String,
    pub language: Language,
    pub scope: Scope,
    /// The method or class name; the file's base name for a file piece; for a
    /// diff piece the innermost unit holding its first line, else the file's
    /// base name.
    pub name: String,
    pub text: String,
    /// 1-based, both ends included.
    pub first_line: u32,
    pub last_line: u32,
    /// The changed lines within the piece.
    pub changed_lines: Vec<u32>,
}
