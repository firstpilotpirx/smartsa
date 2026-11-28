//! The progress bar on the error stream: the indicatif adapter drawing to an
//! in-memory terminal through the gateway.
#![allow(
    clippy::expect_used,
    clippy::unwrap_used,
    reason = "test code: a failed step is a panic"
)]

use std::process::Command;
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

const CHILD: &str = "REPORT_WRITER_PROGRESS_CHILD";

/// Run by `progress_never_reaches_the_standard_output` in a child process:
/// drives the real gateway bar as if the error stream were a terminal.
#[test]
fn child_drives_the_real_progress_bar() {
    if std::env::var_os(CHILD).is_none() {
        return;
    }
    let mut progress = ReportGateway::progress(true);
    progress.start(TOTAL);
    for _ in 0..TOTAL {
        progress.step("N01", "src/auth/login.rs");
    }
    progress.finish();
}

/// Progress on a terminal: the standard output holds no progress.
#[test]
fn progress_never_reaches_the_standard_output() {
    let output = Command::new(std::env::current_exe().unwrap())
        .args([
            "--exact",
            "child_drives_the_real_progress_bar",
            "--nocapture",
        ])
        .env(CHILD, "1")
        .output()
        .unwrap();
    assert!(output.status.success(), "{output:?}");
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(
        !stdout.contains("checking") && !stdout.contains("/200"),
        "progress reached the standard output: {stdout:?}"
    );
}
