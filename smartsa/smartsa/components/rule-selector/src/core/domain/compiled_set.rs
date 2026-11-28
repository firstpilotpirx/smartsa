use globset::GlobSet;
use regex::Regex;

use super::piece::Piece;

/// One language set of a rule with its patterns compiled.
#[derive(Debug, Clone)]
pub struct CompiledSet {
    pub languages: Vec<String>,
    /// `None` is any file of these languages.
    pub paths: Option<GlobSet>,
    pub name: Option<Regex>,
    pub body: Option<Regex>,
    pub skip: Option<Regex>,
}

impl CompiledSet {
    /// Whether `language` is one of this set's languages.
    #[must_use]
    pub fn holds_language(&self, language: &str) -> bool {
        self.languages.iter().any(|own| own == language)
    }

    /// Whether the paths, the name regex and the body regex find the piece
    /// and the skip regex does not.
    #[must_use]
    pub fn matches(&self, piece: &Piece) -> bool {
        self.paths
            .as_ref()
            .is_none_or(|set| set.is_match(&piece.path))
            && self.name.as_ref().is_none_or(|re| re.is_match(&piece.name))
            && self.body.as_ref().is_none_or(|re| re.is_match(&piece.text))
            && !self
                .skip
                .as_ref()
                .is_some_and(|re| re.is_match(&piece.text))
    }
}

#[cfg(test)]
#[path = "compiled_set_test.rs"]
mod compiled_set_test;
