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
    /// The Java package, Go package, Rust module path, Python module or
    /// TypeScript path without extension; empty when none.
    pub package: String,
    /// The chain of the types that hold the piece, outermost first, joined by
    /// the language's separator; empty for a file piece.
    pub class: String,
    /// The method or function name; empty for a class or file piece.
    pub function: String,
    /// The method's header; empty for a class or file piece.
    pub signature: String,
    /// The package (left out for TypeScript), class and function, the
    /// non-empty ones joined by the language's separator.
    pub place: String,
    /// The method's code before the change; only for a change piece.
    pub before: Option<BeforeCode>,
    /// The commit messages of the piece's file; only for a change piece.
    pub message: Option<String>,
    /// The short form of a class or class change piece; `None` for any
    /// other piece.
    pub short: Option<ShortForm>,
}

/// The short form of a class: its declaration line and the first line of
/// each direct member, each with its file line number.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ShortForm {
    /// `(file line, line text)` in file order.
    pub lines: Vec<(u32, String)>,
    /// The same for the class before the change; only for a class change
    /// piece.
    pub before: Option<Vec<(u32, String)>>,
}

/// A method's code before the change.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BeforeCode {
    pub text: String,
    /// The method's first line in the old file, 1-based.
    pub first_line: u32,
}
