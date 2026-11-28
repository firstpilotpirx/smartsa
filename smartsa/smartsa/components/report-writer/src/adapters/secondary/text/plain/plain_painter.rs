use crate::adapters::secondary::text::span_painter::SpanPainter;
use crate::core::domain::span::Span;

/// Drops every role: the span's text alone.
#[derive(Debug, Clone, Copy, Default)]
pub struct PlainPainter;

impl SpanPainter for PlainPainter {
    fn paint(&self, span: &Span) -> String {
        span.text.clone()
    }
}
