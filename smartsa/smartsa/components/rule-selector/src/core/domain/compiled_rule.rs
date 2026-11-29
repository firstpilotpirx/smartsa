use super::compiled_set::CompiledSet;
use super::detector_result::DetectorResult;
use super::line_limit::LineLimit;
use super::piece::Piece;
use super::piece_form::PieceForm;

/// One rule with every pattern of its language sets compiled.
#[derive(Debug, Clone)]
pub struct CompiledRule {
    pub id: String,
    pub name: String,
    /// `method`, `change`, `class`, `class_change`, `file`, `package` or `diff`.
    pub scope: String,
    /// `None` takes the shared limit.
    pub lines: Option<LineLimit>,
    pub votes: u32,
    /// The rule fits only a piece that has a commit message.
    pub needs_message: bool,
    pub sets: Vec<CompiledSet>,
}

impl CompiledRule {
    /// Whether the rule has the piece's scope and has a language set that
    /// holds the piece's language.
    #[must_use]
    pub fn applies(&self, piece: &Piece) -> bool {
        self.scope == piece.scope && self.set_for(&piece.language).is_some()
    }

    /// Whether every filter passes: [`Self::applies`], the commit message
    /// when the rule needs one, the size limit (the rule's, else `shared`) and
    /// the patterns of the piece's language set.
    #[must_use]
    pub fn fits(&self, piece: &Piece, shared: LineLimit) -> bool {
        self.detect(piece, shared) == Some(DetectorResult::Asked)
    }

    /// The detector result of a piece the rule applies to: the first detector
    /// that turns it away, in the order message, paths, size, name regex,
    /// body regex, skip regex, else `Asked`. `None` when the rule does not
    /// apply.
    #[must_use]
    pub fn detect(&self, piece: &Piece, shared: LineLimit) -> Option<DetectorResult> {
        self.detect_form(piece, shared).map(|(result, _)| result)
    }

    /// [`Self::detect`] with the form the rule is asked about: when the
    /// whole piece is over the size limit and its short form is within it,
    /// the size detector passes on the short form.
    #[must_use]
    pub fn detect_form(
        &self,
        piece: &Piece,
        shared: LineLimit,
    ) -> Option<(DetectorResult, PieceForm)> {
        if self.scope != piece.scope {
            return None;
        }
        let set = self.set_for(&piece.language)?;
        let limit = self.lines.unwrap_or(shared);
        let mut form = PieceForm::Full;
        let miss = if self.needs_message && !piece.has_message {
            Some(DetectorResult::Message)
        } else if let Some(paths) = set.paths_miss(piece) {
            Some(paths)
        } else if limit.holds(piece.line_count()) {
            set.pattern_miss(piece)
        } else if piece.short_lines.is_some_and(|lines| limit.holds(lines)) {
            form = PieceForm::Short;
            set.pattern_miss(piece)
        } else {
            Some(DetectorResult::Size)
        };
        Some(match miss {
            Some(result) => (result, PieceForm::Full),
            None => (DetectorResult::Asked, form),
        })
    }

    /// The language set that holds `language`; the settings check allows one.
    fn set_for(&self, language: &str) -> Option<&CompiledSet> {
        self.sets.iter().find(|set| set.holds_language(language))
    }
}

#[cfg(test)]
#[path = "compiled_rule_test.rs"]
mod compiled_rule_test;
