use super::piece::Piece;

/// What pairing found for a pair of a two-file rule.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Pairing {
    /// The pair piece: the tested method of the pair file.
    Found(Box<Piece>),
    /// No pair piece, and why: the pair is not checked.
    Missing(NoPair),
}

/// Why a piece that a two-file rule fits has no pair.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NoPair {
    /// No candidate pair file exists.
    NoPairFile,
    /// The pair file has no method the test calls.
    NoTestedMethod,
}

impl NoPair {
    /// The words of the dry run mark and the verbose note.
    #[must_use]
    pub fn text(self) -> &'static str {
        match self {
            Self::NoPairFile => "no pair file",
            Self::NoTestedMethod => "no tested method",
        }
    }
}
