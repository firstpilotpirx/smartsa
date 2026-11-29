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
    /// The scope of the piece: `diff`, `method`, `change`, `class` or `file`.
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
    /// The method's or class's code before the change; `None` for any piece
    /// that is not a change or class change piece. A piece with it is asked
    /// with the change template.
    pub before: Option<String>,
    /// The old file's line of the first line of `before`, 1-based.
    pub before_first_line: u32,
    /// The commit messages of the change; `None` when there is no commit.
    pub message: Option<String>,
    /// The file line of each line of `text`, for a piece whose lines are not
    /// one run (a short form); `None` numbers them from `first_line`.
    pub line_numbers: Option<Vec<u32>>,
    /// The old file line of each line of `before`; `None` numbers them from
    /// `before_first_line`.
    pub before_line_numbers: Option<Vec<u32>>,
}
