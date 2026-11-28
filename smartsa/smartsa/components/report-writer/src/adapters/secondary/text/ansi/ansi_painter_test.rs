use super::AnsiPainter;
use crate::adapters::secondary::text::span_painter::SpanPainter;
use crate::core::domain::severity::Severity;
use crate::core::domain::span::{Role, Span};

#[test]
fn an_error_is_red_and_bold() {
    let painted = AnsiPainter.paint(&Span::new("✗ error", Role::Severity(Severity::Error)));
    assert!(
        painted.contains("\x1b[1;31m") || painted.contains("\x1b[31;1m"),
        "{painted:?}"
    );
    assert!(painted.contains("✗ error"));
}

#[test]
fn plain_text_and_padding_stay_unstyled() {
    assert_eq!(
        AnsiPainter.paint(&Span::new("  A rule", Role::Plain)),
        "  A rule"
    );
    assert_eq!(AnsiPainter.paint(&Span::new("   ", Role::Dim)), "   ");
}
