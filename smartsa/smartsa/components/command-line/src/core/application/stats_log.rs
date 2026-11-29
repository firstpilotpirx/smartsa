use std::path::Path;

use crate::core::domain::stats_record::StatsRecord;

/// Port: the stats file a check run appends its records to.
pub trait StatsLog {
    /// Appends `records` to the file at `path` in one write, creating its
    /// folder when missing.
    ///
    /// # Errors
    ///
    /// The reason the file cannot be written.
    fn append(&self, path: &Path, records: &[StatsRecord]) -> Result<(), String>;
}
