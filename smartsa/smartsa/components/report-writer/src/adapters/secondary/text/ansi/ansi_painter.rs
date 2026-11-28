use owo_colors::{OwoColorize, Style};

use crate::adapters::secondary::text::span_painter::SpanPainter;
use crate::core::domain::severity::Severity;
use crate::core::domain::span::{Role, Span};

/// Paints each role in the look of the agreed report mock with terminal
/// colour codes; padding and plain text stay unstyled.
#[derive(Debug, Clone, Copy, Default)]
pub struct AnsiPainter;

/// The look of a role; `None` for text with no look.
fn style(role: Role) -> Option<Style> {
    let style = Style::new();
    Some(match role {
        Role::Plain | Role::Reason => return None,
        Role::HeaderName => style.bold().magenta(),
        Role::Path => style.bold().cyan(),
        Role::Position | Role::Dim => style.dimmed(),
        Role::Severity(Severity::Error) | Role::ExitFail => style.bold().red(),
        Role::Severity(Severity::Warning) => style.yellow(),
        Role::Severity(Severity::Hint) => style.blue(),
        Role::RuleId => style.bold(),
        Role::Quote => style.underline(),
        Role::Ok | Role::ExitPass => style.green(),
    })
}

impl SpanPainter for AnsiPainter {
    fn paint(&self, span: &Span) -> String {
        match style(span.role) {
            Some(style) if !span.text.trim().is_empty() => {
                span.text.style(style).to_string()
            }
            _ => span.text.clone(),
        }
    }
}

#[cfg(test)]
#[path = "ansi_painter_test.rs"]
mod ansi_painter_test;
