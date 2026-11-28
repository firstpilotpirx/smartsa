/// A piece of code to check.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PieceInput {
    pub path: String,
    pub language: String,
    pub text: String,
    /// The file line of the piece's first line, 1-based.
    pub first_line: u32,
    /// The file lines the diff changed inside the piece.
    pub changed_lines: Vec<u32>,
}
