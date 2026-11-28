use super::span::Span;

/// One report line: its spans in order; no span is a blank line.
pub type Line = Vec<Span>;

/// A laid-out report, ready for a writer.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Report {
    pub lines: Vec<Line>,
}

impl Report {
    /// Each line's text with every role dropped.
    #[must_use]
    pub fn lines_text(&self) -> Vec<String> {
        self.lines
            .iter()
            .map(|line| line.iter().map(|span| span.text.as_str()).collect())
            .collect()
    }
}
