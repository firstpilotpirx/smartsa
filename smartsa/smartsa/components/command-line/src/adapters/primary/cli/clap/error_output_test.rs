use super::write_error;
use crate::core::application::run_failure::RunFailure;

fn failure() -> RunFailure {
    RunFailure {
        text: "bad value fatal for --fail-on".into(),
        hint: "use one of: error, warning, hint, never".into(),
    }
}

fn written(color: bool) -> String {
    let mut out = Vec::new();
    write_error(&mut out, &failure(), color).unwrap();
    String::from_utf8(out).unwrap()
}

#[test]
fn plain_output_is_an_error_line_and_a_hint_line() {
    assert_eq!(
        written(false),
        "error: bad value fatal for --fail-on\nhint: use one of: error, warning, hint, never\n"
    );
}

#[test]
fn coloured_output_holds_colour_codes_and_the_same_text() {
    let text = written(true);
    assert!(text.contains("\u{1b}["), "{text:?}");
    let plain: String = strip_codes(&text);
    assert_eq!(
        plain,
        "error: bad value fatal for --fail-on\nhint: use one of: error, warning, hint, never\n"
    );
}

/// The text with every `ESC [ … m` sequence removed.
fn strip_codes(text: &str) -> String {
    let mut plain = String::new();
    let mut chars = text.chars();
    while let Some(c) = chars.next() {
        if c == '\u{1b}' {
            for c in chars.by_ref() {
                if c == 'm' {
                    break;
                }
            }
        } else {
            plain.push(c);
        }
    }
    plain
}
