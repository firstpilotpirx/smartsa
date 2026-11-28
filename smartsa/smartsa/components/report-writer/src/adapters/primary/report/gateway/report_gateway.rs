use std::io::{self, Write};

use indicatif::TermLike;

use super::progress_handle::ProgressHandle;
use super::report_request::ReportRequest;
use crate::adapters::secondary::progress::indicatif::indicatif_progress::IndicatifProgress;
use crate::adapters::secondary::text::text_writer::TextWriter;
use crate::core::application::color_decision::use_color;
use crate::core::application::decide_exit::decide_exit;
use crate::core::application::layout::{ReportContent, layout};
use crate::core::application::report_writer::ReportWriter;
use crate::core::domain::fail_on::FailOn;
use crate::core::domain::finding::Finding;
use crate::core::domain::report_exit::ReportExit;

/// The entry point other components call to report a finished check.
#[derive(Debug, Clone, Copy, Default)]
pub struct ReportGateway;

impl ReportGateway {
    /// The exit of a finished check by the failure level.
    #[must_use]
    pub fn exit(findings: &[Finding], fail_on: FailOn) -> ReportExit {
        decide_exit(findings, fail_on)
    }

    /// Writes the text report of a finished check to `out` and returns its
    /// exit.
    ///
    /// # Errors
    /// When `out` fails.
    pub fn write(request: &ReportRequest, out: &mut dyn Write) -> io::Result<ReportExit> {
        let color = use_color(request.color, &request.env, request.stdout_is_terminal);
        let content = ReportContent {
            facts: &request.facts,
            findings: &request.findings,
            counts: request.counts,
            duration: request.duration,
            fail_on: request.fail_on,
            color,
            verbosity: request.verbosity,
            calls: &request.calls,
        };
        let writer = if color {
            TextWriter::ansi()
        } else {
            TextWriter::plain()
        };
        writer.write(&layout(&content), out)?;
        Ok(Self::exit(&request.findings, request.fail_on))
    }

    /// The progress bar of the checks on the process's error stream, drawn
    /// only when `stderr_is_terminal`; never on the standard output.
    #[must_use]
    pub fn progress(stderr_is_terminal: bool) -> ProgressHandle {
        ProgressHandle::new(Box::new(IndicatifProgress::stderr(stderr_is_terminal)))
    }

    /// The progress bar on `term` in place of the error stream, for tests.
    #[doc(hidden)]
    #[must_use]
    pub fn progress_on(term: Box<dyn TermLike>, is_terminal: bool) -> ProgressHandle {
        ProgressHandle::new(Box::new(IndicatifProgress::on_term(term, is_terminal)))
    }
}
