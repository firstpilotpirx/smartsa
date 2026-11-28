/// What the selector reads of one piece of code.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PieceSpec {
    /// Repository-relative, with `/`.
    pub path: String,
    /// A config language id: `go`, `java`, `python`, `rust`, `typescript`.
    pub language: String,
    /// `method`, `class`, `file` or `diff`.
    pub scope: String,
    pub name: String,
    pub text: String,
    pub first_line: u32,
    pub last_line: u32,
}
