//! Steps of the report capability. Every name of a severity or level lives
//! here, never in the `.feature` files.

use std::collections::BTreeSet;
use std::time::Duration;

use cucumber::{given, then, when};
use report_writer::{Call, CallOutcome, FailOn, Finding, ReportGateway, Severity, Verbosity};

use super::world::ReportWorld;

fn severity_of(name: &str) -> Severity {
    match name {
        "error" => Severity::Error,
        "warning" => Severity::Warning,
        "hint" => Severity::Hint,
        other => panic!("no severity is known for {other:?}"),
    }
}

fn level_of(name: &str) -> FailOn {
    match name {
        "error" => FailOn::Error,
        "warning" => FailOn::Warning,
        "hint" => FailOn::Hint,
        "never" => FailOn::Never,
        other => panic!("no failure level is known for {other:?}"),
    }
}

/// The severity as the plain report shows it.
fn plain_label(severity: Severity) -> &'static str {
    match severity {
        Severity::Error => "[error]",
        Severity::Warning => "[warn]",
        Severity::Hint => "[hint]",
    }
}

fn plural(count: u64, word: &str) -> String {
    if count == 1 {
        format!("{count} {word}")
    } else {
        format!("{count} {word}s")
    }
}

/// The line that starts the finding: `  <line>:<column>` and its severity.
fn finding_line(lines: &[&str], finding: &Finding) -> usize {
    let start = format!("  {}:{} ", finding.line, finding.column);
    lines
        .iter()
        .position(|l| l.starts_with(&start))
        .unwrap_or_else(|| panic!("no line starts with {start:?} in:\n{}", lines.join("\n")))
}

// ---- Given ----

#[given(
    regex = r"^a finished check with one (error|warning|hint) and the failure level (error|warning|hint|never)$"
)]
fn one_finding_and_level(world: &mut ReportWorld, severity: String, level: String) {
    world.add_finding(severity_of(&severity));
    world.fail_on = level_of(&level);
}

#[given("a finished check with two findings in one file and one finding in another file")]
fn findings_in_two_files(world: &mut ReportWorld) {
    // Out of order on purpose: the report sorts by path, then line.
    world.add_finding_at(
        "src/billing/invoice.go",
        (15, 2),
        Severity::Hint,
        ("U02", "Mixed units of measurement"),
        "timeout := 30 * time.Millisecond + retryDelaySec",
        "milliseconds and seconds are added together",
    );
    world.add_finding_at(
        "src/auth/login.rs",
        (87, 12),
        Severity::Warning,
        ("C06", "Copy-paste with an incomplete replacement"),
        "user.email = other.name",
        "the copied line still uses name where email was meant",
    );
    world.add_finding_at(
        "src/auth/login.rs",
        (42, 5),
        Severity::Error,
        ("N01", "Query method with a side effect"),
        "fn is_valid(&mut self)",
        "the name promises a check, but the method also resets the counter",
    );
}

#[given(
    regex = r"^a finished check with one error, two warnings and no hint, (\d+) model calls, (\d+) cache hits and (\d+) unchecked pairs, lasting (\d+) seconds$"
)]
fn summary_check(world: &mut ReportWorld, calls: u64, cache_hits: u64, unchecked: u64, secs: u64) {
    findings_in_two_files(world);
    world.findings[0].severity = Severity::Warning;
    world.counts.calls = calls;
    world.counts.cache_hits = cache_hits;
    world.counts.unchecked = unchecked;
    world.duration = Duration::from_secs(secs);
}

#[given(regex = r"^a finished check of (\d+) pieces with no finding$")]
fn clean_check(world: &mut ReportWorld, pieces: u64) {
    world.facts.pieces = pieces;
    world.findings.clear();
}

// ---- When ----

#[when("the exit code is decided")]
fn exit_decided(world: &mut ReportWorld) {
    world.exit = Some(ReportGateway::exit(&world.findings, world.fail_on));
}

#[when("the report is written")]
fn report_written(world: &mut ReportWorld) {
    world.write();
}

// ---- Then ----

#[then(regex = r"^the exit code is (\d+)$")]
fn exit_code_is(world: &mut ReportWorld, code: i32) {
    let exit = world.exit.expect("the exit code was decided");
    assert_eq!(exit.code(), code, "the exit was {exit:?}");
}

#[then(
    "the report starts with a header line naming smartsa, its version, the mode, the file, piece and rule counts and the model"
)]
fn header_line(world: &mut ReportWorld) {
    let facts = &world.facts;
    let expected = format!(
        "SmartSA {} · {} · {} · {} · {} · {}",
        facts.version,
        facts.mode,
        plural(facts.files, "file"),
        plural(facts.pieces, "piece"),
        plural(facts.rules, "rule"),
        facts.model
    );
    assert_eq!(world.lines()[0], expected);
}

#[then("each file path appears once, followed by its findings in line order")]
fn paths_once_in_line_order(world: &mut ReportWorld) {
    let lines = world.lines();
    let paths: BTreeSet<&str> = world.findings.iter().map(|f| f.path.as_str()).collect();
    let mut last_path_at = 0;
    for path in paths {
        let at: Vec<usize> = (0..lines.len()).filter(|&i| lines[i] == path).collect();
        assert_eq!(
            at.len(),
            1,
            "{path} is not shown once:\n{}",
            lines.join("\n")
        );
        assert!(at[0] > last_path_at, "{path} is out of path order");
        assert_eq!(lines[at[0] - 1], "", "no blank line before {path}");
        last_path_at = at[0];
        let mut own: Vec<&Finding> = world.findings.iter().filter(|f| f.path == path).collect();
        own.sort_by_key(|f| (f.line, f.column));
        let mut previous = at[0];
        for finding in own {
            let index = finding_line(&lines, finding);
            assert!(
                index > previous,
                "finding at line {} is out of order",
                finding.line
            );
            previous = index;
        }
        let next_blank = (at[0]..lines.len())
            .find(|&i| lines[i].is_empty())
            .unwrap_or(lines.len());
        assert!(
            previous < next_blank,
            "a finding of {path} is outside its file block"
        );
    }
}

#[then(
    "each finding shows its line and column, its severity, its rule id and name, its quote and its reason"
)]
fn finding_parts(world: &mut ReportWorld) {
    let lines = world.lines();
    for finding in &world.findings {
        let index = finding_line(&lines, finding);
        let line = lines[index];
        let rest = line[format!("  {}:{}", finding.line, finding.column).len()..].trim_start();
        let label = plain_label(finding.severity);
        assert!(rest.starts_with(label), "no {label} in {line:?}");
        let rule = rest[label.len()..].trim_start();
        assert_eq!(rule, format!("{}  {}", finding.rule_id, finding.rule_name));
        assert_eq!(lines[index + 1].trim_start(), finding.quote);
        assert_eq!(
            lines[index + 2].trim_start(),
            format!("→ {}", finding.reason)
        );
    }
}

#[then(
    regex = r"^after a separator line the summary shows (\d+) errors?, (\d+) warnings?, (\d+) hints?, (\d+) calls, (\d+) cache hits, (\d+) unchecked and the time (\S+)$"
)]
#[allow(
    clippy::too_many_arguments,
    reason = "one parameter per count the step names"
)]
fn summary_shows(
    world: &mut ReportWorld,
    errors: u64,
    warnings: u64,
    hints: u64,
    calls: u64,
    cached: u64,
    unchecked: u64,
    time: String,
) {
    let lines = world.lines();
    let separator = lines
        .iter()
        .position(|l| *l == "─".repeat(60))
        .unwrap_or_else(|| panic!("no separator line in:\n{}", lines.join("\n")));
    assert_eq!(
        lines[separator - 1],
        "",
        "no blank line before the separator"
    );
    let files: BTreeSet<&str> = world.findings.iter().map(|f| f.path.as_str()).collect();
    let expected = format!(
        "[error] {}   [warn] {}   [hint] {}     {} · {} · {cached} cached · {unchecked} unchecked · {time}",
        plural(errors, "error"),
        plural(warnings, "warning"),
        plural(hints, "hint"),
        plural(files.len() as u64, "file"),
        plural(calls, "call"),
    );
    assert_eq!(lines[separator + 1], expected);
}

#[then(regex = r"^the report shows a line saying no findings in (\d+) pieces$")]
fn no_findings_line(world: &mut ReportWorld, pieces: u64) {
    let lines = world.lines();
    let expected = format!("[ok] no findings in {}", plural(pieces, "piece"));
    assert!(
        lines.contains(&expected.as_str()),
        "no line {expected:?} in:\n{}",
        lines.join("\n")
    );
}

#[then(regex = r"^the exit line gives exit code (\d+)$")]
fn exit_line_code(world: &mut ReportWorld, code: i32) {
    let lines = world.lines();
    let last = lines.last().copied().unwrap_or_default();
    assert!(
        last.starts_with(&format!("exit {code}: ")),
        "the last line is {last:?}"
    );
    assert_eq!(world.exit.expect("the report was written").code(), code);
}

#[then("the last line gives the exit code and the failure level that set it")]
fn exit_line(world: &mut ReportWorld) {
    let lines = world.lines();
    let worst = world
        .findings
        .iter()
        .map(|f| f.severity)
        .max()
        .expect("a finding");
    assert_eq!(worst, Severity::Error, "this step expects an error finding");
    let level = world.fail_on.as_str();
    assert_eq!(
        lines.last().copied(),
        Some(format!("exit 1: an error finding (--fail-on {level})").as_str())
    );
}

// ---- Colour ----

/// The severity marks the report shows with colour, in the order error,
/// warning, hint.
const SYMBOLS: [&str; 3] = ["✗ error", "⚠ warning", "● hint"];
const LABELS: [&str; 3] = ["[error]", "[warn]", "[hint]"];
const ESC: &str = "\x1b[";

/// The report with every colour code taken out.
fn without_codes(text: &str) -> String {
    let mut out = String::new();
    let mut rest = text;
    while let Some(start) = rest.find(ESC) {
        out.push_str(&rest[..start]);
        let after = &rest[start + ESC.len()..];
        let end = after.find('m').map_or(after.len(), |i| i + 1);
        rest = &after[end..];
    }
    out.push_str(rest);
    out
}

/// Each finding line's mark, after its position, codes taken out.
fn finding_marks(world: &ReportWorld) -> Vec<String> {
    let text = without_codes(world.output.as_deref().expect("the report was written"));
    let mut findings = world.findings.clone();
    findings.sort_by(|a, b| (&a.path, a.line, a.column).cmp(&(&b.path, b.line, b.column)));
    let lines: Vec<&str> = text.lines().collect();
    findings
        .iter()
        .map(|finding| {
            let line = lines[finding_line(&lines, finding)];
            line[format!("  {}:{}", finding.line, finding.column).len()..]
                .trim_start()
                .to_owned()
        })
        .collect()
}

fn assert_marks(world: &ReportWorld, marks: [&str; 3]) {
    let shown = finding_marks(world);
    for (rest, mark) in shown.iter().zip(marks) {
        assert!(
            rest.starts_with(mark),
            "{rest:?} does not start with {mark:?}"
        );
    }
}

#[given("a finished check with one error, one warning and one hint")]
fn one_of_each(world: &mut ReportWorld) {
    world.add_finding(Severity::Error);
    world.add_finding(Severity::Warning);
    world.add_finding(Severity::Hint);
}

#[when("the report is written to a terminal")]
fn written_to_terminal(world: &mut ReportWorld) {
    world.stdout_is_terminal = true;
    world.write();
}

#[when("the report is written to a file")]
fn written_to_file(world: &mut ReportWorld) {
    world.stdout_is_terminal = false;
    world.write();
}

#[then("the report holds colour codes")]
fn holds_codes(world: &mut ReportWorld) {
    let text = world.output.as_deref().expect("the report was written");
    assert!(text.contains(ESC), "no colour codes in:\n{text}");
}

#[then("the report holds no colour codes")]
fn holds_no_codes(world: &mut ReportWorld) {
    let text = world.output.as_deref().expect("the report was written");
    assert!(!text.contains(ESC), "colour codes in:\n{text:?}");
}

#[then("the severities show as the symbols for error, warning and hint")]
fn shows_symbols(world: &mut ReportWorld) {
    assert_marks(world, SYMBOLS);
}

#[then("the severities show as [error], [warn] and [hint]")]
fn shows_labels(world: &mut ReportWorld) {
    assert_marks(world, LABELS);
}

// ---- Quiet and verbose ----

#[given("a finished check with two findings")]
fn two_findings(world: &mut ReportWorld) {
    world.add_finding(Severity::Error);
    world.add_finding(Severity::Warning);
}

#[given("a finished check with one model call of 1.2 seconds and one cache hit")]
fn one_call_and_one_hit(world: &mut ReportWorld) {
    world.add_finding(Severity::Error);
    world.calls = vec![
        Call {
            rule_id: "N01".to_owned(),
            path: "src/auth/login.rs".to_owned(),
            line: 40,
            outcome: CallOutcome::Took(Duration::from_millis(1200)),
        },
        Call {
            rule_id: "C06".to_owned(),
            path: "src/billing/invoice.go".to_owned(),
            line: 10,
            outcome: CallOutcome::Cached,
        },
    ];
    world.counts.calls = 1;
    world.counts.cache_hits = 1;
}

#[when("the report is written in quiet mode")]
fn written_quiet(world: &mut ReportWorld) {
    world.verbosity = Verbosity::Quiet;
    world.write();
}

#[when("the report is written in verbose mode")]
fn written_verbose(world: &mut ReportWorld) {
    world.verbosity = Verbosity::Verbose;
    world.write();
}

#[then("the report is one line: the summary")]
fn only_the_summary(world: &mut ReportWorld) {
    let lines = world.lines();
    assert_eq!(lines.len(), 1, "more than one line:\n{}", lines.join("\n"));
    assert!(
        lines[0].starts_with("[error] 1 error   [warn] 1 warning   [hint] 0 hints     "),
        "not the summary: {:?}",
        lines[0]
    );
}

/// The call lines between the `calls` title and the separator.
fn call_lines(world: &ReportWorld) -> Vec<String> {
    let lines = world.lines();
    let title = lines
        .iter()
        .position(|l| *l == "calls")
        .unwrap_or_else(|| panic!("no calls block in:\n{}", lines.join("\n")));
    let separator = lines
        .iter()
        .position(|l| *l == "─".repeat(60))
        .unwrap_or_else(|| panic!("no separator in:\n{}", lines.join("\n")));
    assert!(title < separator, "the calls block is after the separator");
    lines[title + 1..separator]
        .iter()
        .take_while(|l| !l.is_empty())
        .map(|l| (*l).to_owned())
        .collect()
}

#[then("before the separator the report lists both calls with their rule, file and line")]
fn lists_both_calls(world: &mut ReportWorld) {
    let lines = call_lines(world);
    assert_eq!(lines.len(), world.calls.len(), "calls: {lines:?}");
    for (line, call) in lines.iter().zip(&world.calls) {
        let start = format!("  {}  {}:{} ", call.rule_id, call.path, call.line);
        assert!(
            line.starts_with(&start),
            "{line:?} does not start with {start:?}"
        );
    }
}

#[then("the first shows 1.2s and the second shows that it came from the cache")]
fn first_time_second_cached(world: &mut ReportWorld) {
    let lines = call_lines(world);
    assert!(lines[0].ends_with(" 1.2s"), "{:?}", lines[0]);
    assert!(lines[1].ends_with(" cached"), "{:?}", lines[1]);
}
