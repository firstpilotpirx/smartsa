use std::io::{self, Write};

use super::ansi::ansi_painter::AnsiPainter;
use super::plain::plain_painter::PlainPainter;
use super::span_painter::SpanPainter;
use crate::core::application::report_writer::ReportWriter;
use crate::core::domain::report::Report;

/// The text report writer: one output line per report line, each span
/// painted by its role.
pub struct TextWriter {
    painter: Box<dyn SpanPainter>,
}

impl TextWriter {
    /// A writer that paints spans with `painter`.
    #[must_use]
    pub fn new(painter: Box<dyn SpanPainter>) -> Self {
        Self { painter }
    }

    /// A writer with no colour.
    #[must_use]
    pub fn plain() -> Self {
        Self::new(Box::new(PlainPainter))
    }

    /// A writer with terminal colour codes.
    #[must_use]
    pub fn ansi() -> Self {
        Self::new(Box::new(AnsiPainter))
    }
}

impl ReportWriter for TextWriter {
    fn write(&self, report: &Report, out: &mut dyn Write) -> io::Result<()> {
        for line in &report.lines {
            let text: String = line.iter().map(|span| self.painter.paint(span)).collect();
            writeln!(out, "{text}")?;
        }
        Ok(())
    }
}
