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
    /// Where the piece stands, as the cutter found it; empty when unknown.
    pub facts: PieceFacts,
    /// The method's code before the change; only for a change piece.
    pub before: Option<BeforeCode>,
    /// The commit messages of the piece's file; only for a change piece.
    pub message: Option<String>,
    /// The short form of a class piece; only for a class the cutter could
    /// shorten.
    pub short: Option<ShortForm>,
}

impl Piece {
    /// The piece has a commit message that is not empty.
    #[must_use]
    pub fn has_message(&self) -> bool {
        self.message
            .as_ref()
            .is_some_and(|text| !text.trim().is_empty())
    }
}

/// A method's code before the change and its first line in the old file.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BeforeCode {
    pub text: String,
    pub first_line: u32,
}

/// A class's short form: its lines with their file line numbers, and the
/// short form before the change for a class change.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ShortForm {
    pub lines: Vec<(u32, String)>,
    pub before: Option<Vec<(u32, String)>>,
}

/// The package, class chain, function, signature and place of a piece.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct PieceFacts {
    pub package: String,
    pub class: String,
    pub function: String,
    pub signature: String,
    pub place: String,
}
