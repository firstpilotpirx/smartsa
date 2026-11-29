/// A piece of code as another component reads it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PieceView {
    /// Repository-relative, with `/`.
    pub path: String,
    /// The settings file's language id: a code id (`java`, `go`, `rust`,
    /// `python`, `typescript`) or a config id (`toml`, `yaml`, `json`, `xml`,
    /// `gradle`, `gomod`, `dockerfile`, `sql`).
    pub language: String,
    /// `diff`, `method`, `change`, `class` or `file`.
    pub scope: String,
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
    /// The chain of the types that hold the piece, joined by the language's
    /// separator; empty for a file piece.
    pub class: String,
    /// The method or function name; empty for a class or file piece.
    pub function: String,
    /// The method's header; empty for a class or file piece.
    pub signature: String,
    /// The package (left out for TypeScript), class and function, the
    /// non-empty ones joined by the language's separator.
    pub place: String,
    /// The method's code before the change; only for a change piece.
    pub before: Option<BeforeCodeView>,
    /// The commit messages of the piece's file; only for a change piece.
    pub message: Option<String>,
}

/// A method's code before the change.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BeforeCodeView {
    pub text: String,
    /// The method's first line in the old file, 1-based.
    pub first_line: u32,
}
