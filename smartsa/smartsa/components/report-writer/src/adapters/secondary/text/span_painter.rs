use crate::core::domain::span::Span;

/// Turns one span into the text a terminal or a file gets.
pub trait SpanPainter {
    fn paint(&self, span: &Span) -> String;
}
