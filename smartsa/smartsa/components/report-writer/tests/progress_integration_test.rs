//! The progress bar on the error stream: the indicatif adapter drawing to an
//! in-memory terminal through the gateway.
#![allow(
    clippy::expect_used,
    clippy::unwrap_used,
    reason = "test code: a failed step is a panic"
)]

use std::thread;
use std::time::Duration;

use indicatif::InMemoryTerm;
use report_writer::ReportGateway;

const TOTAL: u64 = 200;

fn term() -> InMemoryTerm {
    InMemoryTerm::new(4, 120)
}

/// Progress on a terminal: 128 of 200 pairs done.
#[test]
fn progress_on_a_terminal() {
    let term = term();
    // The gateway takes only the error stream: the standard output never
    // reaches the progress bar.
    let mut progress = ReportGateway::progress_on(Box::new(term.clone()), true);
    progress.start(TOTAL);
    for _ in 0..127 {
        progress.step("C06", "src/auth/session.rs");
    }
    // Past the draw rate limit, so the step of pair 128 is drawn.
    thread::sleep(Duration::from_millis(200));
    progress.step("N01", "src/auth/login.rs");

    let shown = term.contents();
    assert!(shown.contains("checking"), "no progress line in {shown:?}");
    assert!(shown.contains("128/200"), "no 128/200 in {shown:?}");
    assert!(
        shown.contains("N01 · src/auth/login.rs"),
        "no current rule and file in {shown:?}"
    );
    let eta = shown
        .split("ETA ")
        .nth(1)
        .unwrap_or_else(|| panic!("no time left in {shown:?}"));
    let left: String = eta.chars().take_while(|c| !c.is_whitespace()).collect();
    assert!(
        left.ends_with('s') && left.chars().next().is_some_and(|c| c.is_ascii_digit()),
        "the time left {left:?} is not like 48s or 1m12s"
    );

    progress.finish();
    assert_eq!(term.contents().trim(), "", "the bar was not cleared");
}

/// No progress in a pipe: the error stream is not a terminal.
#[test]
fn no_progress_in_a_pipe() {
    let term = term();
    let mut progress = ReportGateway::progress_on(Box::new(term.clone()), false);
    progress.start(TOTAL);
    for _ in 0..TOTAL {
        progress.step("N01", "src/auth/login.rs");
    }
    thread::sleep(Duration::from_millis(200));
    progress.step("N01", "src/auth/login.rs");
    progress.finish();
    assert_eq!(
        term.contents(),
        "",
        "progress reached a non-terminal stream"
    );
}

/// Progress on a terminal: the standard output holds no progress. The real
/// bar draws to the process error stream, which a test cannot make a
/// terminal, so this reads the code that picks the stream: the gateway's
/// `progress` and the indicatif adapter take the error stream and never name
/// the standard output.
#[test]
fn progress_never_reaches_the_standard_output() {
    let root = env!("CARGO_MANIFEST_DIR");
    let adapter = std::fs::read_to_string(format!(
        "{root}/src/adapters/secondary/progress/indicatif/indicatif_progress.rs"
    ))
    .unwrap();
    let gateway = std::fs::read_to_string(format!(
        "{root}/src/adapters/primary/report/gateway/report_gateway.rs"
    ))
    .unwrap();
    let progress_fn = gateway
        .split("pub fn progress(")
        .nth(1)
        .and_then(|rest| rest.split("\n    }").next())
        .expect("no ReportGateway::progress");

    assert!(
        adapter.contains("ProgressDrawTarget::stderr()"),
        "the adapter does not draw to the error stream"
    );
    assert!(
        progress_fn.contains("IndicatifProgress::stderr("),
        "the gateway's progress does not use the error-stream adapter"
    );
    for (name, code) in [
        ("adapter", adapter.as_str()),
        ("gateway progress", progress_fn),
    ] {
        assert!(
            !code.contains("stdout"),
            "the {name} names the standard output"
        );
    }
}
