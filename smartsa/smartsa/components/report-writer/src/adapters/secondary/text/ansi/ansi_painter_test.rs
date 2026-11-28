use super::*;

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

/// The SGR codes of the first escape sequence, sorted: `\x1b[1;31m` → `[1, 31]`.
fn codes(painted: &str) -> Vec<u8> {
    let start = painted.find("\x1b[").map_or(painted.len(), |i| i + 2);
    let rest = &painted[start..];
    let end = rest.find('m').unwrap_or(0);
    let mut codes: Vec<u8> = rest[..end]
        .split(';')
        .filter_map(|c| c.parse().ok())
        .collect();
    codes.sort_unstable();
    codes
}

#[test]
fn every_role_has_the_look_of_the_mock() {
    let looks = [
        (Role::HeaderName, vec![1, 35]),
        (Role::Path, vec![1, 36]),
        (Role::Position, vec![2]),
        (Role::Dim, vec![2]),
        (Role::Severity(Severity::Warning), vec![33]),
        (Role::Severity(Severity::Hint), vec![34]),
        (Role::RuleId, vec![1]),
        (Role::Quote, vec![4]),
        (Role::ExitFail, vec![1, 31]),
        (Role::ExitPass, vec![32]),
        (Role::Ok, vec![32]),
    ];
    for (role, want) in looks {
        let painted = AnsiPainter.paint(&Span::new("text", role));
        assert_eq!(codes(&painted), want, "{role:?} painted as {painted:?}");
    }
    assert_eq!(
        AnsiPainter.paint(&Span::new("→ why", Role::Reason)),
        "→ why"
    );
}
