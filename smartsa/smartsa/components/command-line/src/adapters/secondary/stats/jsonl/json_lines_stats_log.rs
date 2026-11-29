use std::fs::{self, OpenOptions};
use std::io::Write as _;
use std::path::Path;

use serde_json::json;

use crate::core::application::stats_log::StatsLog;
use crate::core::domain::stats_record::StatsRecord;

/// The stats file as JSON Lines: one JSON object per record and line.
#[derive(Debug, Clone, Copy, Default)]
pub struct JsonLinesStatsLog;

impl JsonLinesStatsLog {
    #[must_use]
    pub fn new() -> Self {
        Self
    }
}

impl StatsLog for JsonLinesStatsLog {
    fn append(&self, path: &Path, records: &[StatsRecord]) -> Result<(), String> {
        let text: String = records
            .iter()
            .map(|record| json_line(record) + "\n")
            .collect();
        if let Some(folder) = path
            .parent()
            .filter(|folder| !folder.as_os_str().is_empty())
        {
            fs::create_dir_all(folder).map_err(|error| error.to_string())?;
        }
        OpenOptions::new()
            .create(true)
            .append(true)
            .open(path)
            .and_then(|mut file| file.write_all(text.as_bytes()))
            .map_err(|error| error.to_string())
    }
}

/// The record as one JSON object with no line break.
#[must_use]
pub fn json_line(record: &StatsRecord) -> String {
    json!({
        "time": record.time,
        "version": record.version,
        "commit": record.commit,
        "mode": record.mode,
        "model": record.model,
        "file": record.file,
        "piece": record.piece,
        "scope": record.scope,
        "language": record.language,
        "lines": format!("{}-{}", record.first_line, record.last_line),
        "rule": record.rule,
        "result": record.result,
        "answer": record.answer,
        "cached": record.cached,
        "ms": record.ms,
    })
    .to_string()
}

#[cfg(test)]
#[path = "json_lines_stats_log_test.rs"]
mod json_lines_stats_log_test;
