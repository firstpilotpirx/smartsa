/// What the filters read of one piece of code.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Piece {
    /// Repository-relative, with `/`.
    pub path: String,
    /// A settings language id: `go`, `java`, `python`, `rust`, `typescript`,
    /// `toml`, `yaml`, `json`, `xml`, `gradle`, `gomod`, `dockerfile`, `sql`.
    pub language: String,
    /// `method`, `change`, `class`, `file` or `diff`.
    pub scope: String,
    pub name: String,
    pub text: String,
    pub first_line: u32,
    pub last_line: u32,
    /// Whether the mode gave the piece a commit message.
    pub has_message: bool,
}

impl Piece {
    /// The number of lines from the first to the last, both included.
    #[must_use]
    pub fn line_count(&self) -> u32 {
        self.last_line
            .saturating_sub(self.first_line)
            .saturating_add(1)
    }
}

#[cfg(test)]
#[path = "piece_test.rs"]
mod piece_test;
