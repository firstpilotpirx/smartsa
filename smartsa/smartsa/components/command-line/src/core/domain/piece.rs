use super::scope::Scope;

/// A piece of changed code: what one rule is asked about.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Piece {
    pub path: String,
    /// The settings language id: `java`, `go`, `rust`, `python`, `typescript`,
    /// `toml`, `yaml`, `json`, `xml`, `gradle`, `gomod`, `dockerfile`, `sql`.
    pub language: String,
    pub scope: Scope,
    pub name: String,
    pub text: String,
    /// The first and last line, 1-based and inclusive.
    pub first_line: u32,
    pub last_line: u32,
    pub changed_lines: Vec<u32>,
}
