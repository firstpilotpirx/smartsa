/// A piece of code to check, with the facts the cutter found about it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PieceInput {
    pub path: String,
    pub language: String,
    /// The package or module of the piece; empty when it has none.
    pub package: String,
    /// The chain of types holding the piece, joined by the separator.
    pub class: String,
    /// The method or function name; empty when the piece has none.
    pub function: String,
    /// The declaration without its body; empty when the piece has none.
    pub signature: String,
    /// The scope of the piece: `diff`, `method`, `class` or `file`.
    pub scope: String,
    /// The package, class and function joined by the separator.
    pub place: String,
    pub text: String,
    /// The file line of the piece's first line, 1-based.
    pub first_line: u32,
    /// The file line of the piece's last line, 1-based.
    pub last_line: u32,
    /// The file lines the diff changed inside the piece.
    pub changed_lines: Vec<u32>,
}
