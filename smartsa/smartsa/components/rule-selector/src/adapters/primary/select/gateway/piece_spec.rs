/// What the selector reads of one piece of code.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PieceSpec {
    /// Repository-relative, with `/`.
    pub path: String,
    /// A settings language id: `go`, `java`, `python`, `rust`, `typescript`,
    /// `toml`, `yaml`, `json`, `xml`, `gradle`, `gomod`, `dockerfile`, `sql`.
    pub language: String,
    /// `method`, `change`, `class`, `class_change`, `file`, `package` or `diff`.
    pub scope: String,
    pub name: String,
    pub text: String,
    pub first_line: u32,
    pub last_line: u32,
    /// Whether the mode gave the piece a commit message.
    pub has_message: bool,
    /// The line count of the piece's short form; only a class or class
    /// change piece has one.
    pub short_lines: Option<u32>,
}
