use std::io::{self, Write};

use crate::core::domain::report::Report;

/// The port every report format writes through.
pub trait ReportWriter {
    /// Writes the laid-out report to `out`.
    ///
    /// # Errors
    /// When `out` fails.
    fn write(&self, report: &Report, out: &mut dyn Write) -> io::Result<()>;
}
