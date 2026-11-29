use std::path::PathBuf;

use super::color_choice::ColorChoice;
use super::fail_on::FailOn;
use super::line_limit::LineLimit;

/// The `settings` part of the merged settings.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Settings {
    pub model: String,
    /// The temperature as written (`0`, `0.2`): no float in the core.
    pub temperature: String,
    pub exclude_paths: Vec<String>,
    /// The folders and files to read rule files from, as written.
    pub rule_paths: Vec<String>,
    /// The ids and id prefixes of the rules turned on.
    pub rules: Vec<String>,
    pub lines: LineLimit,
    pub only_changed_lines: bool,
    pub llm_url: String,
    pub llm_api_key_env: String,
    pub llm_timeout_seconds: u32,
    pub llm_retries: u32,
    pub parallel: u32,
    pub base: String,
    pub fail_on: FailOn,
    pub color: ColorChoice,
    pub cache: bool,
    pub cache_dir: PathBuf,
    /// Whether a check run appends its stats records.
    pub stats: bool,
    /// The folder of the monthly stats files.
    pub stats_dir: PathBuf,
}
