/// A piece of code as another component reads it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PieceView {
    /// Repository-relative, with `/`.
    pub path: String,
    /// The settings file's language id: a code id (`java`, `go`, `rust`,
    /// `python`, `typescript`) or a config id (`toml`, `yaml`, `json`, `xml`,
    /// `gradle`, `gomod`, `dockerfile`, `sql`).
    pub language: String,
    /// `diff`, `method`, `class` or `file`.
    pub scope: String,
    pub name: String,
    pub text: String,
    /// 1-based, both ends included.
    pub first_line: u32,
    pub last_line: u32,
    /// The changed lines within the piece.
    pub changed_lines: Vec<u32>,
}
